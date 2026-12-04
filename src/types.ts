/**
 * Tipos compartidos con el núcleo (Rust).
 * Contrato completo: docs/investigacion/05-app-de-escritorio.md
 */

/** Respuesta del command `get_app_info`. */
export type AppInfo = {
  name: string;
  version: string;
  toggleShortcut: string;
};
