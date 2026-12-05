# Compilar y probar en Windows

Guía para compilar meeting-notes en un PC con Windows y probarlo (D41). El código ya está preparado ([research/08-windows.md](research/08-windows.md)); falta comprobarlo en un Windows de verdad. De momento no hay compilación de Windows en GitHub Actions, ni instalador firmado.

## Qué hace falta

Windows 10 (versión 1809 o posterior) u 11, de 64 bits, y:

| Qué | Cómo |
|---|---|
| **Herramientas de C++ de Visual Studio** | Instala [Build Tools for Visual Studio](https://visualstudio.microsoft.com/es/visual-cpp-build-tools/) y marca la carga de trabajo **«Desarrollo para el escritorio con C++»**. No hace falta Visual Studio completo |
| **Rust** | Con [rustup](https://rustup.rs) (`rustup-init.exe`), con las opciones por defecto. Usa el compilador de Microsoft (`x86_64-pc-windows-msvc`) |
| **Node.js 22** o posterior | Desde [nodejs.org](https://nodejs.org) |
| **Git** | Desde [git-scm.com](https://git-scm.com), para clonar el repositorio (es privado: necesitas acceso) |
| WebView2 | Viene con Windows 11 y con Windows 10 actualizado. Si falta, el instalador de la app lo descarga |

Después de instalar Rust o Node, **abre una terminal nueva** para que se encuentren.

## Compilar

En PowerShell:

```powershell
git clone https://github.com/SepiaTB/meeting-notes.git
cd meeting-notes
node scripts/build-windows.mjs
```

El script:

1. comprueba los requisitos y dice cómo instalar lo que falte;
2. instala las dependencias de la interfaz (`npm ci`);
3. compila el instalador con `npm run tauri build -- --bundles nsis`.

La primera compilación tarda bastante (descarga y compila todas las dependencias de Rust, y ONNX Runtime). Al terminar dice dónde está el instalador: `src-tauri\target\release\bundle\nsis\meeting-notes_<versión>_x64-setup.exe`.

Opciones:

- `--comprobar`: solo comprueba los requisitos.
- `--con-tests`: pasa también los tests de la interfaz y del núcleo antes de compilar.

Para desarrollar con la ventana abierta y recarga en caliente, como en el Mac: `npm run tauri dev`.

## Instalar

Doble clic en el `-setup.exe`. Como el instalador no está firmado, **Windows SmartScreen** avisa la primera vez: «Más información» → «Ejecutar de todos modos».

La app aparece en la **bandeja del sistema** (junto al reloj; puede estar en la flecha de iconos ocultos), con el icono de la app en color.

## Probar

Sigue [manual-testing.md](manual-testing.md), con estas diferencias:

- **Permisos.** No hay permiso de grabación del sistema como en macOS. El micro sí: Configuración → Privacidad y seguridad → Micrófono → «Permitir que las aplicaciones de escritorio accedan al micrófono» tiene que estar activado.
- **Audio del sistema.** Se graba con el *loopback* de WASAPI sobre la salida por defecto. Comprueba que «Otros» se transcribe con Teams, con un vídeo y con auriculares Bluetooth.
- **Eco sin auriculares.** Con altavoces, lo que dicen los demás no debe aparecer como «Yo».
- **Teams sigue oyéndote** mientras se graba (Windows comparte el micro).
- **Notas con Claude Code.** Se lanza con `cmd /C claude`. Si Claude Code está instalado y con sesión iniciada en esa terminal, «Probar conexión» debe decir que está instalado.
- **API keys.** Se guardan en el Administrador de credenciales de Windows (Credenciales de Windows → «com.meetingnotes.desktop»).
- **Copiar notas** desde el menú del icono de la bandeja.

### Dónde están los datos

| Qué | Carpeta |
|---|---|
| Reuniones (audio, transcripción, notas) | `%APPDATA%\com.meetingnotes.desktop\meetings` |
| Modelos | `%APPDATA%\com.meetingnotes.desktop\models` |
| Ajustes | `%APPDATA%\com.meetingnotes.desktop\settings.json` |
| Logs | `%LOCALAPPDATA%\com.meetingnotes.desktop\logs` |

Si algo falla, el log es lo más útil: anota la versión (aparece en el menú del icono), qué hacías y adjunta el log.

## Problemas conocidos

- **Whisper (catalán) todavía no está en Windows.** La sección Modelos lo enseña como «Solo en Mac por ahora». En Windows compilarlo necesitaría además LLVM; se añadirá cuando la versión de Windows esté probada.

- **Compilar para Windows desde el Mac** (`cargo check --target x86_64-pc-windows-msvc`) se para al compilar los recursos de Windows: necesita `llvm-rc` o `rc.exe`. Hay que compilar en Windows.
