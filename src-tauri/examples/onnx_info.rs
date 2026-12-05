//! Shows the inputs and outputs of an ONNX model (diagnostics).
fn main() -> anyhow::Result<()> {
    let path = std::env::args().nth(1).expect("missing model path");
    let session = ort::session::Session::builder()
        .map_err(|e| anyhow::anyhow!("{e}"))?
        .commit_from_file(&path)
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    for i in session.inputs() {
        println!("input {:?}: {:?}", i.name(), i.dtype());
    }
    for o in session.outputs() {
        println!("output {:?}: {:?}", o.name(), o.dtype());
    }
    Ok(())
}
