//! Muestra las entradas y salidas de un modelo ONNX (diagnóstico).
fn main() -> anyhow::Result<()> {
    let path = std::env::args().nth(1).expect("falta el modelo");
    let session = ort::session::Session::builder()
        .map_err(|e| anyhow::anyhow!("{e}"))?
        .commit_from_file(&path)
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    for i in session.inputs() {
        println!("entrada {:?}: {:?}", i.name(), i.dtype());
    }
    for o in session.outputs() {
        println!("salida {:?}: {:?}", o.name(), o.dtype());
    }
    Ok(())
}
