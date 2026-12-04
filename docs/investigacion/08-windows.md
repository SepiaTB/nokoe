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
| Notas con Claude Code | ⚠️ Ahora se lanza `claude` con `/bin/zsh -lc`. En Windows hay que lanzarlo con `cmd /C` |
| Copiar notas desde el menú del icono | ⚠️ Usa `pbcopy`, que es de macOS. Hay que pasar al plugin de portapapeles de Tauri |
| Icono de la bandeja | ⚠️ El de macOS es una plantilla negra que el sistema colorea. En Windows hay que dar uno en color, o se pierde en la barra oscura |
| Firma | ⚠️ Sin certificado, Windows SmartScreen avisa la primera vez («Ejecutar de todos modos») |

## Qué haría falta

1. **Código (pequeño):** los tres puntos ⚠️ de la tabla. Los dos primeros no necesitan ninguna decisión y van a la lista de pendientes.
2. **Compilación:** un trabajo `windows-latest` en el workflow Compilar, que genere el instalador `.msi` o `.exe`. Los runners de Windows gastan cuota más deprisa que los de Linux (menos que los de macOS). Compilar desde el Mac es posible (cargo-xwin), pero frágil.
3. **Prueba real:** alguien con Windows que lo instale y repase [pruebas.md](../pruebas.md): permisos del micro, audio del sistema, eco y notas.

**Para decidir:**
- ¿Añadimos Windows al workflow Compilar?
- ¿Quién lo prueba?
- ¿Firmamos el instalador o asumimos el aviso de SmartScreen?
