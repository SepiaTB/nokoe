# meeting-notes: contexto para Claude

- **Idioma:** conversación y documentación en español.
- **Qué es:** app Tauri v2 de barra de menús que transcribe en local el micro y el audio del sistema y genera notas con IA. Ver `README.md`.
- **Antes de proponer cambios de arquitectura**, leer `docs/decisiones.md`. Si una decisión cambia, se marca como sustituida y se añade la nueva; no se borra.
- **Decisiones cerradas:**
  - El núcleo es nativo en Rust, sin Python.
  - Parakeet v3 vía `transcribe-rs` es el motor por defecto y ya está validado por el uso diario con Handy: no proponer pruebas previas.
  - ownscribe está descartado como núcleo.
- **Referencia de código:** Meetily (MIT). Para consultarlo, clonarlo en una carpeta temporal, no dentro de este repositorio. Si se copia código, mantener la atribución MIT.
- **Arquitectura:**
  - La interfaz y el núcleo se comunican por commands y events de Tauri (contrato en `docs/investigacion/05-app-de-escritorio.md`).
  - El motor de transcripción va detrás de un trait.
  - Micro y sistema se procesan como canales separados y siempre se guardan dos WAV a disco.
- **Documentar sobre la marcha:** las decisiones nuevas van a `docs/decisiones.md`, y los hallazgos de investigación a `docs/investigacion/`.
- **Nunca subir a git** `archivo/` (exportaciones de conversaciones), modelos ni grabaciones.
