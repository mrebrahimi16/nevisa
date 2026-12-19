use std::{ffi::c_void, sync::{Arc, atomic::{AtomicBool,AtomicUsize,Ordering}, mpsc}, thread};

type Block = Box<[i16]>;
type Callback = extern "C" fn(*mut c_void, *const i16, usize) -> bool;

unsafe extern "C" {
    // The backend invokes the callback synchronously on the capture thread.
    fn capture(context: *mut c_void, callback: Callback) -> i32;
}

struct Input {
    stop: Arc<AtomicBool>,
    count: Arc<AtomicUsize>,
    sender: mpsc::SyncSender<Block>,
    ready: Option<mpsc::Sender<()>>,
    overflow: bool,
}

extern "C" fn receive(ctx: *mut c_void, samples: *const i16, len: usize) -> bool {
    let input = unsafe { &mut *ctx.cast::<Input>() };
    if len != 0 {
        let block = unsafe { std::slice::from_raw_parts(samples, len) };
        if let Some(ready) = input.ready.take() { let _ = ready.send(()); }
        input.count.fetch_add(len, Ordering::Relaxed);
        if let Err(e) = input.sender.try_send(block.into()) {
            input.overflow = matches!(e, mpsc::TrySendError::Full(_));
            return false;
        }
    }
    !input.stop.load(Ordering::Acquire)
}

pub struct Recording {
    pub blocks: mpsc::Receiver<Block>,
    pub captured: Arc<AtomicUsize>,
    thread: thread::JoinHandle<Result<(), String>>,
}

impl Recording {
    pub fn start(stop: Arc<AtomicBool>) -> Result<Self, String> {
        let (sender, blocks) = mpsc::sync_channel(600);
        let (ready, opened) = mpsc::channel();
        let captured = Arc::new(AtomicUsize::new(0));
        let mut input = Input { stop, count: captured.clone(), sender, ready: Some(ready), overflow:false };
        let thread = thread::Builder::new().spawn(move || {
            let code = unsafe { capture((&mut input as *mut Input).cast(), receive) };
            if input.overflow { return Err("Recognition fell behind".into()); }
            if code != 0 { return Err(format!("Check microphone access and input device ({code})")); }
            Ok(())
        }).map_err(|e|e.to_string())?;
        if opened.recv().is_err() {
            return Err(thread.join().ok().and_then(Result::err).unwrap_or_else(||"Microphone unavailable".into()));
        }
        Ok(Self { blocks, captured, thread })
    }

    pub fn finish(self) -> Result<(), String> {
        self.thread.join().map_err(|_|"Microphone thread failed")?
    }
}

pub fn pcm(sample:i16) -> f32 { sample as f32 / 32768.0 }
