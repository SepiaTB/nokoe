import type { AppInfo } from "../types";

export function SettingsView({ info }: { info: AppInfo | null }) {
  return (
    <section className="panel settings">
      <label>
        Motor de transcripción
        <select disabled value="parakeet-v3">
          <option value="parakeet-v3">Parakeet v3 (local)</option>
        </select>
      </label>

      <label>
        Proveedor de IA para las notas
        <select disabled value="none">
          <option value="none">Sin configurar</option>
        </select>
      </label>

      <label>
        Atajo para mostrar u ocultar la ventana
        <input disabled readOnly value={info?.toggleShortcut ?? ""} />
      </label>

      <p className="placeholder">
        Los ajustes se irán activando en las próximas fases.
      </p>
    </section>
  );
}
