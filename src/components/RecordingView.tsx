export function RecordingView() {
  return (
    <section className="panel">
      <div className="status">
        <span className="dot" aria-hidden="true" />
        <span>Sin grabar</span>
      </div>

      <button className="primary" disabled title="Llega en la fase 1">
        Iniciar grabación
      </button>

      <div className="transcript" aria-label="Transcripción">
        <p className="placeholder">
          Aquí irán apareciendo las frases mientras se habla, separadas en
          «Yo» (micrófono) y «Otros» (audio del sistema).
        </p>
      </div>
    </section>
  );
}
