# Versión para Windows

Análisis para decidir (4 de diciembre de 2026). Pregunta: ¿qué tan lejos estamos de compilarla para Windows, para quienes no usan Mac?

## Respuesta corta

Cerca. No es un cambio de dirección: todas las piezas del núcleo funcionan en Windows y solo hay un puñado de detalles de macOS en nuestro código. Lo que de verdad falta es **compilar en Windows** (con un runner de GitHub Actions o un PC) y **probarlo en un Windows real**.

## Las piezas, una a una

| Pieza | Windows |
|---|---|
| Tauri (ventana, icono de la bandeja, atajos) | ✅ Oficial. El icono va en la bandeja del sistema en lugar de la barra de menús |
| Captura con `cpal` | ✅ WASAPI. El audio del sistema se captura igual que en Mac: abriendo una entrada sobre el dispositivo de salida («loopback»). En modo compartido, así que no bloquea el micro a Teams |
| Cancelación de eco (`sonora`) | ✅ Rust puro, con SSE2/AVX2 |
| Parakeet (`transcribe-rs` + ONNX Runtime) | ✅ `ort` trae ONNX Runtime precompilado para Windows |
| API keys (`keyring`) | ✅ Administrador de credenciales de Windows |
| Papelera (`trash`) | ✅ |
| Notas con Claude Code | ✅ Hecho: en Windows se lanza con `cmd /C` (que encuentra `claude.cmd`); en macOS, con una shell de login |
| Copiar notas desde el menú del icono | ✅ Hecho: plugin de portapapeles de Tauri en lugar de `pbcopy` |
| Icono de la bandeja | ✅ Hecho: fuera de macOS se usa el icono de la app, en color (la plantilla negra se perdería en una barra oscura) |
| Firma | ⚠️ Sin certificado, Windows SmartScreen avisa la primera vez («Ejecutar de todos modos») |

## Qué haría falta

1. **Código:** hecho (5 de diciembre). Comprobar que compila desde el Mac (`cargo check --target x86_64-pc-windows-msvc`) llega a las dependencias, pero se para en el script de Tauri que compila los recursos de Windows (icono y manifiesto con `tauri-winres`), porque necesita `llvm-rc` o `rc.exe`. Para comprobarlo de verdad hay que compilar en Windows o en un runner de GitHub.
2. **Compilación:** un trabajo `windows-latest` en el workflow Compilar, que genere el instalador `.msi` o `.exe`. Los runners de Windows gastan cuota más deprisa que los de Linux (menos que los de macOS). Compilar desde el Mac es posible (cargo-xwin), pero frágil.
3. **Prueba real:** alguien con Windows que lo instale y repase [manual-testing.md](../manual-testing.md): permisos del micro, audio del sistema, eco y notas.

**Para decidir:**
- ¿Añadimos Windows al workflow Compilar?
- ¿Quién lo prueba?
- ¿Firmamos el instalador o asumimos el aviso de SmartScreen?

**Decidido (5 de diciembre, D41):** una guía y un script para compilar en un PC con Windows. Lo prueba alguien con un PC con Windows. De momento, ni workflow ni firma: SmartScreen avisará la primera vez.

**Hecho (5 de diciembre):** guía y script en [building-windows.md](../building-windows.md). Falta compilarlo y probarlo en un PC.
