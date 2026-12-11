use std::{error::Error, fs, path::Path};
use tinyasr::{Files, Models};

pub fn load_models(directory: &Path) -> Result<Models, Box<dyn Error>> {
    let asr = fs::read(directory.join("en-fa.tzf"))?;
    let vad = fs::read(directory.join("silero_vad.onnx"))?;
    let mut models = Models::load(Files { asr: &asr, vad: &vad })?;
    models.set_threads(std::thread::available_parallelism().map_or(1, |n| n.get().min(4)));
    Ok(models)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_models_return_an_error() {
        let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("missing-model-directory");
        assert!(load_models(&missing).is_err());
    }
}
