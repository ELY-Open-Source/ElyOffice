//! The add-account dialog (MAIL-01, 02).

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    data_display::DescriptionList,
    feedback::InlineMessage,
    forms::{Choice, Input, PasswordInput, Select, Switch},
    overlays::Dialog,
    primitives::Severity,
};
use ely_mail_engine::{Auth, Error, Extension, ProxyFault, Reason, Security, Token};
use gpui::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Styled as _, WeakEntity, Window, div,
};

use crate::{
    adding::{Adding, Step},
    kinds::{APPLE_ACCOUNT, GOOGLE_APP_PASSWORDS, KINDS, Kind, MAIL_126, MAIL_163, QQ_MAIL},
    mail::{Mail, text},
    view::auth,
};

type Edit = fn(&mut Adding, &str, &mut App);

/// A segmented choice whose change edits the dialog.
fn choice(
    this: &WeakEntity<Mail>,
    id: &'static str,
    picked: &str,
    options: impl IntoIterator<Item = (&'static str, SharedString)>,
    edit: Edit,
) -> SegmentedControl {
    let this = this.clone();
    options
        .into_iter()
        .fold(
            SegmentedControl::new(id, picked.to_owned()),
            |control, (key, label)| control.segment(key, label, None),
        )
        .on_change(move |key, _, cx| {
            this.update(cx, |mail, cx| {
                if let Some(adding) = &mut mail.adding {
                    edit(adding, key, cx);
                    cx.notify();
                }
            })
            .ok();
        })
}

fn security_key(security: Security) -> &'static str {
    match security {
        Security::Tls => "tls",
        Security::StartTls => "starttls",
    }
}

fn security_of(key: &str) -> Security {
    match key {
        "tls" => Security::Tls,
        _ => Security::StartTls,
    }
}

fn auth_key(auth: Auth) -> &'static str {
    match auth {
        Auth::Password => "password",
        Auth::Google => "google",
        Auth::Microsoft => "microsoft",
    }
}

impl Mail {
    pub fn add_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let adding = self.adding.as_ref()?;
        let this = cx.weak_entity();
        let dismiss = {
            let this = this.clone();
            move |_: &mut Window, cx: &mut App| {
                this.update(cx, |mail, cx| mail.close_adding(cx)).ok();
            }
        };
        let kinds = {
            let this = this.clone();
            let choices = KINDS.map(|kind| {
                Choice::new(
                    kind.key(),
                    text(cx, &format!("mail.kind.{}", kind.key()), &[]),
                )
            });
            let label = text(cx, "mail.add.kind", &[]);
            let select = Select::new("mail-add-kind", choices)
                .label(label.clone())
                .selected(adding.kind.key())
                .on_change(move |key, _, cx| {
                    this.update(cx, |mail, cx| {
                        if let (Some(adding), Some(kind)) = (&mut mail.adding, Kind::from_key(key))
                        {
                            adding.set_kind(kind, cx);
                            cx.notify();
                        }
                    })
                    .ok();
                });
            let picker = div().w_full().debug_selector(|| "mail-add-kind".into());
            DescriptionList::new().item(label, picker.child(select))
        };
        let oauth = adding.auth() != Auth::Password;
        let unavailable = match (self.providers)(adding.auth()) {
            Some(Err(Error::Unavailable(name))) => {
                Some(text(cx, &format!("mail.add.unavailable.{name}"), &[]))
            }
            _ => None,
        };
        let cancel = text(cx, "mail.cancel", &[]);
        let (go_key, go): (&str, fn(&mut Mail, &mut Context<Mail>)) = match &adding.step {
            Step::Checked { checked, .. } if checked.passed() => ("mail.add.save", Mail::save),
            Step::Checked { .. } if adding.receiving() => ("mail.add.save_receiving", Mail::save),
            _ if oauth => ("mail.add.sign_in", Mail::sign_in),
            _ => ("mail.add.check", Mail::check),
        };
        let go_label = text(cx, go_key, &[("method", &auth(adding.auth(), cx))]);
        let busy = adding.busy();
        let blocked = busy || (unavailable.is_some() && oauth);
        // Signing in again shows only the sign-in.
        let (title, kinds, fields) = match adding.again {
            Some(id) => (self.again_title(id, cx), None, None),
            None => (
                text(cx, "mail.add.title", &[]),
                Some(kinds),
                Some(self.add_fields(adding, &this, cx)),
            ),
        };
        let dialog = Dialog::new("mail-add", title, dismiss)
            .children(kinds)
            .children(unavailable.map(|words| InlineMessage::new(Severity::Danger, words)))
            .children(fields)
            .children(status(adding, &go_label, cx))
            .action(move |close| {
                Button::new("mail-add-cancel", cancel)
                    .on_click(move |_, window, cx| close(window, cx))
            })
            .action(move |_| {
                Button::new("mail-add-go", go_label)
                    .variant(ButtonVariant::Primary)
                    .loading(busy)
                    .disabled(blocked)
                    .on_click(move |_, _, cx| {
                        this.update(cx, go).ok();
                    })
            });
        Some(dialog.into_any_element())
    }

    fn add_fields(&self, adding: &Adding, this: &WeakEntity<Mail>, cx: &App) -> AnyElement {
        let label = |key: &str| text(cx, key, &[]);
        let field = |input| div().w_full().child(Input::new(input));
        let fields = &adding.fields;
        let password = div().w_full().child(PasswordInput::new(&fields.password));
        match adding.kind {
            Kind::Microsoft => DescriptionList::new()
                .item(label("mail.add.address_hint"), field(&fields.address))
                .into_any_element(),
            Kind::Gmail | Kind::ICloud | Kind::Qq | Kind::Mail163 | Kind::Mail126 => {
                let (words, page) = match adding.kind {
                    Kind::Gmail => ("mail.gmail", GOOGLE_APP_PASSWORDS),
                    Kind::Qq => ("mail.qq", QQ_MAIL),
                    Kind::Mail163 => ("mail.netease", MAIL_163),
                    Kind::Mail126 => ("mail.netease", MAIL_126),
                    _ => ("mail.icloud", APPLE_ACCOUNT),
                };
                let open = Button::new("mail-add-page", label(&format!("{words}.open")))
                    .on_click(move |_, _, cx| cx.open_url(page));
                let rows = DescriptionList::new()
                    .item(label("mail.add.address"), field(&fields.address))
                    .item(label(adding.kind.password_key()), password);
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(label(&format!("{words}.steps")))
                    .child(div().debug_selector(|| "mail-add-page".into()).child(open))
                    .child(rows)
                    .into_any_element()
            }
            Kind::Imap | Kind::Pop => {
                let auths =
                    [Auth::Password, Auth::Microsoft].map(|each| (auth_key(each), auth(each, cx)));
                let methods = choice(
                    this,
                    "mail-add-auth",
                    auth_key(adding.auth),
                    auths,
                    |adding, key, _| {
                        adding.stop();
                        adding.step = Step::Editing;
                        adding.auth = match key {
                            "microsoft" => Auth::Microsoft,
                            _ => Auth::Password,
                        };
                    },
                );
                let securities = |outgoing: bool, picked: Security| {
                    let options = [Security::Tls, Security::StartTls].map(|each| {
                        (
                            security_key(each),
                            label(&format!("mail.security.{}", security_key(each))),
                        )
                    });
                    let id = if outgoing {
                        "mail-add-out-security"
                    } else {
                        "mail-add-in-security"
                    };
                    let edit: Edit = if outgoing {
                        |adding, key, cx| adding.set_security(true, security_of(key), cx)
                    } else {
                        |adding, key, cx| adding.set_security(false, security_of(key), cx)
                    };
                    choice(this, id, security_key(picked), options, edit)
                };
                let mut rows = DescriptionList::new()
                    .item(label("mail.add.address"), field(&fields.address))
                    .item(label("mail.auth.title"), methods);
                if adding.auth == Auth::Password {
                    rows = rows
                        .item(label("mail.add.user"), field(&fields.user))
                        .item(label("mail.add.password"), password);
                }
                if adding.kind == Kind::Pop {
                    let this = this.clone();
                    let keep = Switch::new("mail-add-keep", adding.keep)
                        .name(label("mail.add.keep"))
                        .on_change(move |on, _, cx| {
                            this.update(cx, |mail, cx| {
                                if let Some(adding) = &mut mail.adding {
                                    adding.set_keep(on);
                                    cx.notify();
                                }
                            })
                            .ok();
                        });
                    rows = rows.item(label("mail.add.keep"), keep);
                }
                rows.item(label("mail.add.incoming"), field(&fields.incoming))
                    .item(label("mail.add.port"), field(&fields.incoming_port))
                    .item(
                        label("mail.add.security"),
                        securities(false, adding.incoming_security),
                    )
                    .item(label("mail.add.outgoing"), field(&fields.outgoing))
                    .item(label("mail.add.port"), field(&fields.outgoing_port))
                    .item(
                        label("mail.add.security"),
                        securities(true, adding.outgoing_security),
                    )
                    .into_any_element()
            }
        }
    }
}

/// Each server's answer, or what is under way.
fn status(adding: &Adding, action: &str, cx: &App) -> Option<AnyElement> {
    let line =
        |severity, words: SharedString| InlineMessage::new(severity, words).into_any_element();
    let said = |key: &str, result: &ely_mail_engine::Result<()>| match result {
        Ok(()) => line(
            Severity::Success,
            text(cx, key, &[("result", &text(cx, "mail.check.passed", &[]))]),
        ),
        Err(error) => line(
            Severity::Danger,
            text(cx, key, &[("result", &failure(error, cx))]),
        ),
    };
    Some(match &adding.step {
        Step::Editing => return None,
        Step::Signing => line(Severity::Info, text(cx, "mail.add.signing", &[])),
        Step::Checking => line(Severity::Info, text(cx, "mail.add.checking", &[])),
        Step::Saving => line(Severity::Info, text(cx, "mail.add.saving", &[])),
        Step::Failed(words) => line(Severity::Danger, words.clone()),
        Step::Checked { checked, .. } => div()
            .flex()
            .flex_col()
            .gap_1()
            .child(said("mail.check.incoming", &checked.incoming))
            .child(said("mail.check.outgoing", &checked.outgoing))
            .children(
                advice(adding.kind, checked).map(|key| line(Severity::Info, text(cx, key, &[]))),
            )
            .children(
                adding
                    .receiving()
                    .then(|| line(Severity::Warning, text(cx, "mail.add.receiving_only", &[]))),
            )
            // Nothing saved; entries stay or the account is unchanged.
            .children((!checked.passed() && !adding.receiving()).then(|| {
                let key = if adding.again.is_some() {
                    "mail.add.again_failed"
                } else {
                    "mail.add.not_added"
                };
                line(Severity::Info, text(cx, key, &[("action", action)]))
            }))
            .into_any_element(),
    })
}

/// What to do when a provider refuses the password.
fn advice(kind: Kind, checked: &ely_mail_engine::Checked) -> Option<&'static str> {
    let refused = [&checked.incoming, &checked.outgoing]
        .into_iter()
        .any(|result| matches!(result, Err(Error::Rejected(_))));
    (refused && kind == Kind::Gmail).then_some("mail.gmail.refused")
}

/// Outlook.com's words for an account it holds.
const OUTLOOK_HELD: &str = "User is authenticated but not connected";
/// Exchange's words when the mailbox may not send by SMTP.
const SMTP_DISABLED: &str = "SmtpClientAuthentication is disabled";

/// A server's refusal in the reader's language, its words kept.
pub fn failure(error: &Error, cx: &App) -> SharedString {
    said(&Reason::from(error), cx)
}

/// A kept reason in the reader's language.
pub fn said(reason: &Reason, cx: &App) -> SharedString {
    let (key, detail) = match reason {
        Reason::Connect(detail) => ("mail.error.connect", detail.clone()),
        Reason::Tls(detail) => ("mail.error.tls_failed", detail.clone()),
        Reason::Rejected(detail) if detail.contains(OUTLOOK_HELD) => {
            ("mail.error.outlook_held", detail.clone())
        }
        Reason::Rejected(detail) if detail.contains(SMTP_DISABLED) => {
            ("mail.error.outlook_smtp_disabled", detail.clone())
        }
        Reason::Rejected(detail) => ("mail.error.rejected", detail.clone()),
        Reason::Server(detail) => ("mail.error.server", detail.clone()),
        Reason::Protocol(detail) => ("mail.error.protocol", detail.clone()),
        Reason::Timeout(stage) => return crate::stage::quiet(*stage, cx),
        Reason::Closed(stage) => return crate::stage::closed(*stage, cx),
        Reason::Vault(detail) => ("mail.error.vault", detail.clone()),
        Reason::NoSecret => return text(cx, "mail.error.no_secret", &[]),
        Reason::Store(detail) => ("mail.error.local", detail.clone()),
        Reason::SignIn(detail) => ("mail.error.sign_in", detail.clone()),
        Reason::SignInAgain(detail) => ("mail.error.sign_in_again", detail.clone()),
        Reason::Token(token) => match token {
            Token::Status(status) | Token::Busy(status) => {
                return text(
                    cx,
                    "mail.error.token.status",
                    &[("status", &status.to_string())],
                );
            }
            Token::Unreachable(detail) => ("mail.error.token.unreachable", detail.clone()),
            Token::Unreadable(detail) => ("mail.error.token.unreadable", detail.clone()),
            Token::Stopped(detail) => ("mail.error.token.stopped", detail.clone()),
            Token::IdToken => return text(cx, "mail.error.token.id_token", &[]),
        },
        Reason::Proxy(fault) => return proxy_said(fault, cx),
        Reason::TooLarge { size, limit } => {
            let (size, limit) = sizes(*size, *limit);
            let args = [("size", size.as_str()), ("limit", limit.as_str())];
            return text(cx, "mail.error.too_large", &args);
        }
        Reason::Unsupported(extension) => {
            let key = match extension {
                Extension::EightBitMime => "mail.error.no_8bit",
                Extension::SmtpUtf8 => "mail.error.no_utf8",
                Extension::XOauth2 => "mail.error.no_xoauth2",
                Extension::Auth => "mail.error.no_login",
                Extension::StartTls | Extension::UidPlus => {
                    let name = extension.to_string();
                    return text(cx, "mail.error.unsupported", &[("name", &name)]);
                }
            };
            return text(cx, key, &[]);
        }
        Reason::NotAddress(address) => {
            return text(cx, "mail.error.not_address", &[("address", address)]);
        }
        Reason::Unavailable(name) => {
            return text(cx, &format!("mail.error.unavailable.{name}"), &[]);
        }
        Reason::NoSentFolder => return text(cx, "mail.outbox.no_sent_folder", &[]),
        Reason::AccountGone => return text(cx, "mail.error.account_gone", &[]),
        Reason::TaskBroke(detail) => ("mail.error.task_broke", detail.clone()),
        Reason::Internal(detail) => ("mail.error.internal", detail.clone()),
        Reason::Earlier(detail) => ("mail.error.earlier", detail.clone()),
    };
    text(cx, key, &[("detail", &detail)])
}

/// A proxy fault in the reader's language.
fn proxy_said(fault: &ProxyFault, cx: &App) -> SharedString {
    match fault {
        ProxyFault::NotText { from } => {
            text(cx, "mail.error.proxy.not_text", &[("from", from.as_str())])
        }
        ProxyFault::Port { from, address } => text(
            cx,
            "mail.error.proxy.port",
            &[("from", from.as_str()), ("address", address.as_str())],
        ),
        ProxyFault::Unparsed {
            from,
            address,
            detail,
        } => {
            let args = [
                ("from", from.as_str()),
                ("address", address.as_str()),
                ("detail", detail.as_str()),
            ];
            text(cx, "mail.error.proxy.unparsed", &args)
        }
        ProxyFault::Escaped { from, address } => text(
            cx,
            "mail.error.proxy.escaped",
            &[("from", from.as_str()), ("address", address.as_str())],
        ),
        ProxyFault::NoProxy { from } => {
            text(cx, "mail.error.proxy.no_proxy", &[("from", from.as_str())])
        }
        ProxyFault::Unread { from, detail } => text(
            cx,
            "mail.error.proxy.unread",
            &[("from", from.as_str()), ("detail", detail.as_str())],
        ),
        ProxyFault::Host { host, detail } => text(
            cx,
            "mail.error.proxy.host",
            &[("host", host.as_str()), ("detail", detail.as_str())],
        ),
        ProxyFault::Unsupported(kind) => text(
            cx,
            "mail.error.proxy.unsupported",
            &[("kind", kind.as_str())],
        ),
        ProxyFault::NoAddress { host, kind } => text(
            cx,
            "mail.error.proxy.no_address",
            &[("host", host.as_str()), ("kind", kind.as_str())],
        ),
        ProxyFault::Refused { said, .. } => {
            text(cx, "mail.error.proxy.refused", &[("said", said.as_str())])
        }
        ProxyFault::Password => text(cx, "mail.error.proxy.password", &[]),
        ProxyFault::Garbled => text(cx, "mail.error.proxy.garbled", &[]),
        ProxyFault::TooLong => text(cx, "mail.error.proxy.too_long", &[]),
    }
}

/// Both in the limit's unit; bytes when they read alike.
pub fn sizes(size: u64, limit: u64) -> (String, String) {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let (mut unit, mut scale) = (0, 1.0);
    while limit as f64 / scale >= 1000.0 && unit < UNITS.len() - 1 {
        (unit, scale) = (unit + 1, scale * 1000.0);
    }
    let decimals = usize::from(unit > 0 && (limit as f64 / scale) < 10.0);
    let shown = |bytes: u64| format!("{:.*} {}", decimals, bytes as f64 / scale, UNITS[unit]);
    if unit == 0 || shown(size) == shown(limit) {
        return (format!("{size} B"), format!("{limit} B"));
    }
    (shown(size), shown(limit))
}
