//! French mail protocol stage messages.

pub(super) const FR: &[(&str, &str)] = &[
    (
        "mail.error.timeout_tls",
        "aucune réponse pendant l’établissement d’une connexion sécurisée. Via un proxy, le proxy n’atteint peut-être pas ce serveur : essayez un autre chemin, ou désactivez le proxy",
    ),
    ("mail.stage.connecting", "la connexion"),
    ("mail.stage.proxy", "la connexion via le proxy"),
    ("mail.stage.greeting_wait", "l’attente du message d’accueil"),
    ("mail.stage.tls", "l’ouverture d’une connexion sécurisée"),
    (
        "mail.error.closed",
        "la connexion s’est fermée pendant {detail}, avant la réponse du serveur. Via un proxy, le proxy peut bloquer le port de ce serveur : essayez une autre route ou désactivez le proxy",
    ),
    ("mail.stage.greeting", "la salutation au serveur"),
    ("mail.stage.login", "l’identification"),
    ("mail.stage.logout", "la déconnexion"),
    ("mail.stage.mailboxes", "la liste des boîtes aux lettres"),
    (
        "mail.stage.capabilities",
        "la lecture des capacités du serveur",
    ),
    (
        "mail.stage.identify",
        "l’envoi du nom de l’application au serveur",
    ),
    ("mail.stage.open", "l’ouverture de la boîte aux lettres"),
    (
        "mail.stage.open_drafts",
        "l’ouverture du dossier des brouillons",
    ),
    (
        "mail.stage.open_change",
        "l’ouverture de la boîte aux lettres pour la modifier",
    ),
    ("mail.stage.search_date", "la recherche par date"),
    ("mail.stage.find_moved", "la recherche d’un message déplacé"),
    ("mail.stage.flags", "la lecture des indicateurs"),
    ("mail.stage.headers", "la récupération des en-têtes"),
    ("mail.stage.messages", "la récupération des messages"),
    (
        "mail.stage.structures",
        "la lecture de la structure des messages",
    ),
    ("mail.stage.text", "la récupération du texte des messages"),
    ("mail.stage.check", "la vérification des messages"),
    ("mail.stage.change_flags", "la modification des indicateurs"),
    ("mail.stage.move", "le déplacement des messages"),
    ("mail.stage.remove", "la suppression des messages"),
    ("mail.stage.mark_draft", "le marquage de l’ancien brouillon"),
    (
        "mail.stage.remove_draft",
        "la suppression de l’ancien brouillon",
    ),
    ("mail.stage.save_draft", "l’enregistrement du brouillon"),
    (
        "mail.stage.save_sent",
        "l’enregistrement de la copie envoyée",
    ),
    ("mail.stage.send", "l’envoi"),
    (
        "mail.stage.accept",
        "l’attente de l’acceptation par le serveur",
    ),
    ("mail.stage.list", "la liste des messages"),
    ("mail.stage.fetch_one", "la récupération du message"),
    ("mail.stage.delete_one", "la suppression du message"),
    (
        "mail.error.trust",
        "Le réglage des images de l’expéditeur n’a pas été enregistré : {error}",
    ),
    ("mail.error.connect", "connexion impossible ({detail})"),
    (
        "mail.error.tls_failed",
        "la connexion sécurisée a échoué ({detail})",
    ),
    (
        "mail.error.rejected",
        "le serveur a refusé la connexion : {detail}",
    ),
    (
        "mail.error.outlook_held",
        "Outlook a accepté la connexion mais n’a pas ouvert la boîte aux lettres ({detail}). Sur outlook.live.com, ouvrez Paramètres, Courrier, Transfert et IMAP, puis activez Autoriser les appareils et les applications à utiliser IMAP. Si c’est déjà activé, ouvrez account.live.com/activity, trouvez cette connexion dans Activité récente, choisissez C’était moi, puis réessayez. Si cela échoue encore, contactez le support Microsoft",
    ),
    (
        "mail.error.outlook_smtp_disabled",
        "Microsoft a désactivé la connexion SMTP pour cette boîte aux lettres ({detail}). Un compte Outlook.com personnel n’a aucun réglage pour la réactiver ; ElyMail ne peut donc pas envoyer depuis ce compte",
    ),
    ("mail.error.server", "le serveur a refusé : {detail}"),
    (
        "mail.error.protocol",
        "la réponse du serveur est illisible : {detail}",
    ),
    ("mail.error.timeout", "aucune réponse pendant {detail}"),
    (
        "mail.error.vault",
        "le magasin d’identifiants du système a échoué : {detail}",
    ),
    (
        "mail.error.no_secret",
        "aucun mot de passe ni jeton enregistré pour ce compte ; saisissez-le dans les paramètres du compte ou reconnectez-vous",
    ),
    (
        "mail.error.local",
        "le courrier conservé sur cet ordinateur n’a pas pu être lu ou écrit : {detail}",
    ),
    (
        "mail.error.sign_in",
        "la connexion n’a pas abouti : {detail}",
    ),
    (
        "mail.error.sign_in_again",
        "la connexion a expiré ; reconnectez-vous : {detail}",
    ),
    (
        "mail.error.token.status",
        "le service de connexion a renvoyé {status}, et la réponse est illisible",
    ),
    (
        "mail.error.token.unreachable",
        "connexion impossible au service de connexion ({detail})",
    ),
    (
        "mail.error.token.unreadable",
        "la réponse du service de connexion est illisible ({detail})",
    ),
    (
        "mail.error.token.stopped",
        "la demande de connexion s’est arrêtée de façon inattendue ({detail})",
    ),
    (
        "mail.error.token.id_token",
        "l’identité renvoyée par le service de connexion est illisible",
    ),
    (
        "mail.error.proxy.not_text",
        "{from} n’est pas du texte et ne peut pas être lu",
    ),
    (
        "mail.error.proxy.port",
        "le port de {address} dans {from} est hors limites",
    ),
    (
        "mail.error.proxy.unparsed",
        "{address} dans {from} n’a pas pu être lu : {detail}",
    ),
    (
        "mail.error.proxy.escaped",
        "{address} dans {from} a un nom ou mot de passe échappé ; retirez l’échappement",
    ),
    (
        "mail.error.proxy.no_proxy",
        "{from} est activé, mais il n’indique ni hôte ni port du proxy",
    ),
    (
        "mail.error.proxy.unread",
        "le réglage de proxy {from} n’a pas pu être lu : {detail}",
    ),
    (
        "mail.error.proxy.host",
        "{host} n’est pas un hôte valide ; contournement du proxy inconnu : {detail}",
    ),
    (
        "mail.error.proxy.unsupported",
        "proxys {kind} non pris en charge ; seuls HTTP, HTTPS, SOCKS4, SOCKS4A, SOCKS5 et SOCKS5h",
    ),
    (
        "mail.error.proxy.no_address",
        "{host} n’a pas d’adresse qu’un proxy {kind} puisse porter",
    ),
    (
        "mail.error.proxy.refused",
        "le proxy a refusé le serveur de courrier : {said}",
    ),
    (
        "mail.error.proxy.password",
        "le proxy a refusé le nom d’utilisateur ou le mot de passe",
    ),
    (
        "mail.error.proxy.garbled",
        "la réponse du proxy n’a pas pu être lue",
    ),
    (
        "mail.error.proxy.too_long",
        "le nom du serveur ou de connexion au proxy dépasse 255 octets ; SOCKS ne l’accepte pas",
    ),
    (
        "mail.error.too_large",
        "le message fait {size} ; le serveur accepte au plus {limit}",
    ),
    (
        "mail.error.no_8bit",
        "le corps contient des octets que le serveur n’accepte pas",
    ),
    (
        "mail.error.no_utf8",
        "une adresse ou un en-tête contient des caractères que le serveur n’accepte pas",
    ),
    (
        "mail.error.no_xoauth2",
        "le serveur ne propose pas la connexion de ce compte",
    ),
    (
        "mail.error.no_login",
        "aucune connexion du serveur n’accepte ce compte",
    ),
    (
        "mail.error.unsupported",
        "le serveur ne prend pas en charge {name}",
    ),
    (
        "mail.error.not_address",
        "pas une adresse électronique valide ({address})",
    ),
    (
        "mail.error.unavailable.microsoft",
        "la connexion Microsoft n’est pas dans cette version : compilée sans identifiant client",
    ),
    (
        "mail.error.account_gone",
        "le compte d’envoi a été retiré d’ElyMail",
    ),
    (
        "mail.error.task_broke",
        "la tâche d’envoi s’est arrêtée ; le message a peut-être été envoyé, ou non : {detail}",
    ),
    (
        "mail.error.internal",
        "une erreur interne d’ElyMail, pas du serveur ; signalez-la : {detail}",
    ),
    (
        "mail.error.earlier",
        "une ancienne note, seulement dans son texte d’origine : {detail}",
    ),
    (
        "mail.error.tls",
        "Les connexions sécurisées ne sont pas disponibles : {error}",
    ),
    (
        "mail.error.store",
        "Le stockage du courrier n’est pas ouvert : {error}",
    ),
];
