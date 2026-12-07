//! Spanish ElyMail: what a server went quiet during.

pub(super) const ES: &[(&str, &str)] = &[
    (
        "mail.error.timeout_tls",
        "no hubo respuesta al iniciar una conexión segura. Si usa un proxy, puede que este no llegue a este servidor: pruebe otra ruta o desactive el proxy",
    ),
    ("mail.stage.connecting", "conectar"),
    ("mail.stage.proxy", "conectar a través del proxy"),
    ("mail.stage.greeting_wait", "esperar el saludo"),
    ("mail.stage.tls", "iniciar una conexión segura"),
    (
        "mail.error.closed",
        "la conexión se cerró al {detail}, antes de que el servidor respondiera. A través de un proxy, el proxy puede bloquear el puerto de este servidor: prueba otra ruta o desactiva el proxy",
    ),
    ("mail.stage.greeting", "saludar al servidor"),
    ("mail.stage.login", "iniciar sesión"),
    ("mail.stage.logout", "cerrar sesión"),
    ("mail.stage.mailboxes", "enumerar los buzones"),
    ("mail.stage.capabilities", "leer qué admite el servidor"),
    ("mail.stage.identify", "decir al servidor qué aplicación es"),
    ("mail.stage.open", "abrir el buzón"),
    ("mail.stage.open_drafts", "abrir la carpeta Borradores"),
    ("mail.stage.open_change", "abrir el buzón para modificarlo"),
    ("mail.stage.search_date", "buscar por fecha"),
    ("mail.stage.find_moved", "buscar un mensaje movido"),
    ("mail.stage.flags", "leer las marcas"),
    ("mail.stage.headers", "obtener los encabezados"),
    ("mail.stage.messages", "obtener los mensajes"),
    (
        "mail.stage.structures",
        "leer la estructura de los mensajes",
    ),
    ("mail.stage.text", "obtener el texto del mensaje"),
    ("mail.stage.check", "comprobar los mensajes"),
    ("mail.stage.change_flags", "cambiar las marcas"),
    ("mail.stage.move", "mover los mensajes"),
    ("mail.stage.remove", "eliminar los mensajes"),
    ("mail.stage.mark_draft", "marcar el borrador anterior"),
    ("mail.stage.remove_draft", "eliminar el borrador anterior"),
    ("mail.stage.save_draft", "guardar el borrador"),
    ("mail.stage.save_sent", "guardar la copia enviada"),
    ("mail.stage.send", "enviar"),
    ("mail.stage.accept", "esperar a que el servidor acepte"),
    ("mail.stage.list", "enumerar los mensajes"),
    ("mail.stage.fetch_one", "obtener el mensaje"),
    ("mail.stage.delete_one", "eliminar el mensaje"),
    (
        "mail.error.trust",
        "No se guardó el ajuste de imágenes del remitente: {error}",
    ),
    ("mail.error.connect", "no se puede conectar ({detail})"),
    (
        "mail.error.tls_failed",
        "falló la conexión segura ({detail})",
    ),
    (
        "mail.error.rejected",
        "el servidor rechazó el inicio de sesión: {detail}",
    ),
    (
        "mail.error.outlook_held",
        "Outlook aceptó el inicio de sesión, pero no abrió el buzón ({detail}). En outlook.live.com, abra Configuración, Correo, Reenvío e IMAP, y active Permitir que los dispositivos y las aplicaciones usen IMAP. Si ya está activado, abra account.live.com/activity, busque este inicio de sesión en Actividad reciente, elija He sido yo e inténtelo de nuevo. Si sigue fallando, consulte al soporte de Microsoft",
    ),
    (
        "mail.error.outlook_smtp_disabled",
        "Microsoft ha desactivado el inicio de sesión SMTP en este buzón ({detail}). Una cuenta personal de Outlook.com no tiene ninguna opción para volver a activarlo, así que ElyMail no puede enviar desde ella",
    ),
    ("mail.error.server", "el servidor lo rechazó: {detail}"),
    (
        "mail.error.protocol",
        "no se puede leer la respuesta del servidor: {detail}",
    ),
    ("mail.error.timeout", "no hubo respuesta al {detail}"),
    (
        "mail.error.vault",
        "falló el almacén de credenciales del sistema: {detail}",
    ),
    (
        "mail.error.no_secret",
        "no hay contraseña ni token guardados para esta cuenta; escríbela en Ajustes de la cuenta o inicia sesión otra vez",
    ),
    (
        "mail.error.local",
        "no se pudo leer o escribir el correo guardado en este equipo: {detail}",
    ),
    (
        "mail.error.sign_in",
        "no se completó el inicio de sesión: {detail}",
    ),
    (
        "mail.error.sign_in_again",
        "la sesión caducó; inicia sesión de nuevo: {detail}",
    ),
    (
        "mail.error.token.status",
        "el servicio de inicio de sesión devolvió {status} y la respuesta no se pudo leer",
    ),
    (
        "mail.error.token.unreachable",
        "no se puede conectar con el servicio de inicio de sesión ({detail})",
    ),
    (
        "mail.error.token.unreadable",
        "no se pudo leer la respuesta del servicio de inicio de sesión ({detail})",
    ),
    (
        "mail.error.token.stopped",
        "la solicitud de inicio de sesión se detuvo de improviso ({detail})",
    ),
    (
        "mail.error.token.id_token",
        "no se pudo leer la identidad del servicio de inicio de sesión",
    ),
    (
        "mail.error.proxy.not_text",
        "{from} no es texto y no se puede leer",
    ),
    (
        "mail.error.proxy.port",
        "el puerto de {address} en {from} está fuera de rango",
    ),
    (
        "mail.error.proxy.unparsed",
        "no se pudo leer {address} en {from}: {detail}",
    ),
    (
        "mail.error.proxy.escaped",
        "{address} en {from} tiene un usuario o contraseña con escapes; use uno sin escapes",
    ),
    (
        "mail.error.proxy.no_proxy",
        "{from} está activado, pero no indica host ni puerto del proxy",
    ),
    (
        "mail.error.proxy.unread",
        "no se pudo leer el proxy {from}: {detail}",
    ),
    (
        "mail.error.proxy.host",
        "{host} no es un nombre de host válido, así que no se sabe si omite el proxy: {detail}",
    ),
    (
        "mail.error.proxy.unsupported",
        "los proxies {kind} no se admiten; solo HTTP, HTTPS, SOCKS4, SOCKS4A, SOCKS5 y SOCKS5h",
    ),
    (
        "mail.error.proxy.no_address",
        "{host} no tiene una dirección que un proxy {kind} pueda llevar",
    ),
    (
        "mail.error.proxy.refused",
        "el proxy rechazó el servidor de correo: {said}",
    ),
    (
        "mail.error.proxy.password",
        "el proxy rechazó el nombre de usuario o la contraseña",
    ),
    (
        "mail.error.proxy.garbled",
        "no se pudo leer la respuesta del proxy",
    ),
    (
        "mail.error.proxy.too_long",
        "el nombre del servidor o del proxy supera 255 bytes; SOCKS no lo acepta",
    ),
    (
        "mail.error.too_large",
        "el mensaje tiene {size}; el servidor admite como máximo {limit}",
    ),
    (
        "mail.error.no_8bit",
        "el cuerpo tiene bytes que el servidor no acepta",
    ),
    (
        "mail.error.no_utf8",
        "una dirección o un encabezado tiene caracteres que el servidor no acepta",
    ),
    (
        "mail.error.no_xoauth2",
        "el servidor no ofrece el inicio de sesión de esta cuenta",
    ),
    (
        "mail.error.no_login",
        "ningún inicio de sesión del servidor acepta esta cuenta",
    ),
    ("mail.error.unsupported", "el servidor no admite {name}"),
    (
        "mail.error.not_address",
        "no es una dirección de correo válida ({address})",
    ),
    (
        "mail.error.unavailable.microsoft",
        "el inicio de sesión de Microsoft no está en esta compilación: se compiló sin un ID de cliente",
    ),
    (
        "mail.error.account_gone",
        "la cuenta que enviaba se ha quitado de ElyMail",
    ),
    (
        "mail.error.task_broke",
        "la tarea de envío se detuvo de improviso; el mensaje puede haberse enviado o no: {detail}",
    ),
    (
        "mail.error.internal",
        "un error interno de ElyMail, no del servidor; infórmelo: {detail}",
    ),
    (
        "mail.error.earlier",
        "un registro anterior, solo en su texto original: {detail}",
    ),
    (
        "mail.error.tls",
        "Las conexiones seguras no están disponibles: {error}",
    ),
    (
        "mail.error.store",
        "El almacén de correo no está abierto: {error}",
    ),
];
