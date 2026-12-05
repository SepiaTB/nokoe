# Actualizaciones desde la app y página de descarga

Análisis para decidir (5 de diciembre de 2026). Dos apuntes del usuario que van juntos:

- un aviso de «actualización disponible» con botón para actualizar, como en Handy;
- una página sencilla para descargar los instaladores.

## Respuesta corta

Las dos cosas son sencillas con Tauri y GitHub. Tienen un requisito común: **los ficheros de cada versión tienen que poder descargarse sin iniciar sesión**. Hoy el repositorio es privado, y las releases de un repositorio privado solo las descarga quien tiene acceso. Así que lo primero es decidir dónde se publican las descargas.

## Actualizaciones: el plugin `updater` de Tauri

Es lo que usa Handy.

1. **Una clave propia para firmar las actualizaciones** (minisign, gratis). No tiene nada que ver con la firma de Apple: sirve para que la app solo instale actualizaciones nuestras.
   - La clave privada se guarda en el Llavero del Mac que publica. Si se pierde, las versiones instaladas ya no podrán actualizarse solas y habrá que reinstalar a mano.
2. **Al compilar** (`createUpdaterArtifacts`), Tauri genera además un `.app.tar.gz` firmado.
3. **Un `latest.json`** con la versión, las notas y el enlace de cada plataforma. El script de release lo genera y lo sube con el resto.
4. **En la app**, al abrirla y cada pocas horas, mira `latest.json`. Si hay una versión nueva, aparece un aviso («Versión 0.8.0 disponible · Actualizar»): descarga, instala y reinicia.
   - Sin firma de Apple también funciona. Lo que descarga la propia app no lleva la marca de cuarentena de macOS, así que Gatekeeper solo avisa en la primera instalación.
   - En Windows funciona igual, con el instalador.

## Página de descarga

Una página estática, sin servidor: nombre, una frase, capturas y un botón por plataforma («Descargar para Mac», «Descargar para Windows»). Los botones apuntan a la última versión. Puede salir del propio README y publicarse con GitHub Pages, gratis en repositorios públicos.

## Dónde se publican las descargas

| Opción | Actualizaciones | Página | Código |
|---|---|---|---|
| **Repositorio público** (licencia MIT, ya decidida) | ✅ Releases de GitHub | ✅ GitHub Pages | Público |
| **Repositorio público solo de descargas** (por ejemplo, `meeting-notes-descargas`): releases, `latest.json` y la página; el código se queda en el privado | ✅ | ✅ | Privado |
| **Privado, como ahora** | ❌ Haría falta meter un token de GitHub en la app | ❌ Pages en privado necesita un plan de pago, y las descargas seguirían cerradas | Privado |
| Otro alojamiento (Cloudflare, S3, un servidor de la empresa) | ✅ | ✅ | Privado |

La segunda opción da actualizaciones y página sin abrir el código, y más adelante se puede pasar a la primera sin cambiar nada en la app. El script de release solo cambia el repositorio al que sube.

**Esfuerzo:** pequeño o medio. Son el plugin, la clave, el `latest.json` en el script de release, el aviso en la ventana y la página.

**Para decidir:** quién tiene que poder descargarla y, por tanto, dónde se publica.

**Decidido (5 de diciembre, D45):** este repositorio se hará público, con actualizaciones desde la app y la página en GitHub Pages, cuando la app esté más avanzada y revisada en seguridad. Mientras tanto se sigue en privado y la página se desarrolla en local.
