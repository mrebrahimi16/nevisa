use crate::{audio::{Recording, pcm}, models};
use std::sync::{
    Arc, atomic::{AtomicBool, AtomicUsize, Ordering}, mpsc::{self, Receiver, Sender},
};
use tinyasr::{Event, Session};

#[cfg(windows)]
pub const UPDATE: u32 = 0x8002;
pub const LANGUAGES: [&str; 3] = ["Auto", "English", "Persian"];
pub const PAUSES: [u32; 4] = [500, 1000, 2000, 3000];

pub enum Update {
    Listening,
    Text(String),
    FileProgress(usize),
    FileText(String),
    Language(&'static str),
    Remaining(f32),
    Done(Result<(), String>),
}

pub fn languages(lang: usize) -> &'static [&'static str] {
    match lang {
        1 => &["en"],
        2 => &["fa"],
        _ => &["en", "fa"],
    }
}

pub struct Live {
    pub stop: Arc<AtomicBool>,
    pub updates: Receiver<Update>,
}

struct Worker {
    window: isize,
    tx: Sender<Update>,
    stop: Arc<AtomicBool>,
}

impl Worker {
    fn send(&self, msg: Update) {
        if self.tx.send(msg).is_ok() {
            #[cfg(windows)]
            unsafe { crate::win::PostMessageW(self.window, UPDATE, 0, 0); }
        }
    }

    fn listen(&self, lang: usize, pause: u32) -> Result<(), String> {
        let mic = Recording::start(self.stop.clone())?;
        self.send(Update::Listening);
        let models = match models() {
            Ok(models)=>models,
            Err(error)=>{
                self.stop.store(true,Ordering::Release);
                let _ = mic.finish();
                return Err(error);
            }
        };
        self.decode(&models, lang, pause, mic.blocks.iter(), &mic.captured);
        mic.finish()
    }

    fn decode(&self, models: &tinyasr::Models, lang: usize, pause: u32,
              blocks: impl Iterator<Item = Box<[i16]>>, captured: &AtomicUsize) {
        let mut session = Session::new(models, languages(lang), Default::default());
        session.set_silence_frames(pause.div_ceil(40));
        let mut first = true;
        let mut publish = |events: Vec<Event>| {
            for event in events {
                match event {
                    Event::Commit(words) => {
                        let mut text = String::new();
                        for word in words {
                            if !first && !word.join { text.push(' '); }
                            first = false;
                            text.push_str(&word.text);
                        }
                        if !text.is_empty() { self.send(Update::Text(text)); }
                    }
                    Event::Language(code) if lang == 0 => {
                        self.send(Update::Language(if code == "fa" { LANGUAGES[2] } else { LANGUAGES[1] }));
                    }
                    _ => (),
                }
            }
        };
        let mut audio = Vec::new();
        let mut processed = 0usize;
        let mut reported = 0;
        for block in blocks {
            audio.clear();
            audio.extend(block.iter().copied().map(pcm));
            publish(session.push(&audio));
            processed += audio.len();
            if self.stop.load(Ordering::Acquire) && processed - reported >= 8000 {
                let left = captured.load(Ordering::Relaxed).saturating_sub(processed);
                self.send(Update::Remaining(left as f32 / 16000.));
                reported = processed;
            }
        }
        publish(session.finish());
    }
}

impl Live {
    pub fn start(window: isize, lang: usize, pause: u32,
                 file: Option<std::path::PathBuf>) -> std::io::Result<Self> {
        let (tx, updates) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let worker = Worker { window, tx, stop: stop.clone() };
        std::thread::Builder::new().stack_size(8 * 1024 * 1024).spawn(move || {
            let result = std::panic::catch_unwind(|| match file {
                None => worker.listen(lang, pause),
                Some(path) => {
                    let mut last = 0;
                    let text = crate::files::transcribe(&path, lang, |seconds| {
                        if worker.stop.load(Ordering::Acquire) { return Err("Cancelled".into()); }
                        if seconds > last {
                            worker.send(Update::FileProgress(seconds));
                            last = seconds;
                        }
                        Ok(())
                    })?;
                    worker.send(Update::FileText(text));
                    Ok(())
                }
            })
                .unwrap_or_else(|_| Err("Recognition failed".into()));
            worker.stop.store(true, Ordering::Release);
            worker.send(Update::Done(result));
        })?;
        Ok(Self { stop, updates })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    #[test]
    #[ignore = "requires portable models and an English speech WAV in NEVISA_TEST_WAV"]
    fn english_stream_commits_before_stop() {
        let models = nevisa::load_models(Path::new("dist/Nevisa/models")).unwrap();
        let file = fs::read(std::env::var_os("NEVISA_TEST_WAV").unwrap()).unwrap();
        let samples: Vec<_> = crate::wav(&file).unwrap().chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]])).collect();
        let (tx, updates) = mpsc::channel();
        let worker = Worker { window: 0, tx, stop: Arc::new(AtomicBool::new(false)) };
        let mut text = String::new();
        // TinyASR emits Language only on a switch, not when English stays selected.
        let mut english = Session::new(&models, &["en", "fa"], Default::default()).lang() == "en";
        let mut drain = || {
            for event in updates.try_iter() {
                match event {
                    Update::Text(words) => text.push_str(&words),
                    Update::Language(name) => english = name == LANGUAGES[1],
                    _ => (),
                }
            }
            !text.trim().is_empty()
        };
        let mut committed = false;
        let blocks = samples.chunks(1600).map(Box::from)
            .chain((0..30).map(|_| vec![0i16; 1600].into_boxed_slice()))
            .inspect(|_| committed |= drain());
        worker.decode(&models, 0, 200, blocks, &AtomicUsize::new(samples.len()));
        assert!(committed, "no text delivered during recording");
        assert!(drain() && english && text.chars().any(|c| c.is_ascii_alphabetic()),
                "expected English output, got {text:?}");
        println!("{text}");
    }
}
