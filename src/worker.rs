use crate::Engine;
use std::{
    sync::mpsc::{self, Receiver, SyncSender},
    time::Duration,
};

type Reply = Vec<String>;
struct Request {
    token: String,
    prev_arabic: Option<String>,
    limit: usize,
    learn: Option<String>,
    reply: SyncSender<Reply>,
}

pub struct Worker(SyncSender<Request>);

impl Worker {
    pub fn start() -> std::io::Result<Self> {
        let (tx, rx) = mpsc::sync_channel::<Request>(4);
        std::thread::Builder::new()
            .name("7arf Engine".into())
            .spawn(move || {
                let engine = Engine::connect()
                    .inspect_err(|e| crate::config::status("Engine", e.code()))
                    .ok();
                while let Ok(job) = rx.recv() {
                    if let Some(value) = job.learn {
                        if crate::config::number("Personal", 0) != 0
                            && crate::config::number("Learn", 0) != 0
                            && let Ok(mut words) = crate::vocabulary::read()
                        {
                            words.insert(('L', job.token.to_ascii_lowercase()), value);
                            let _ = crate::vocabulary::write(&words);
                        }
                        continue;
                    }
                    if let Some(active) = engine.as_ref() {
                        match active.query_with_context(
                            &job.token,
                            job.prev_arabic.as_deref(),
                            job.limit,
                        ) {
                            Ok(options) => {
                                let mut merged =
                                    crate::vocabulary::personalize(&job.token, options);
                                merged.truncate(job.limit);
                                let _ = job.reply.try_send(merged);
                            }
                            Err(e) => {
                                crate::config::status("Engine", e.code());
                            }
                        }
                    }
                }
            })?;
        Ok(Self(tx))
    }

    pub fn request(&self, token: &str, prev_arabic: Option<&str>, limit: usize) -> Receiver<Reply> {
        let (reply, rx) = mpsc::sync_channel(1);
        let _ = self.0.try_send(Request {
            learn: None,
            token: token.to_owned(),
            prev_arabic: prev_arabic.map(str::to_owned),
            limit: limit.clamp(3, 15),
            reply,
        });
        rx
    }

    pub fn learn(&self, token: &str, chosen: &str) {
        let _ = self.0.try_send(Request {
            token: token.to_owned(),
            prev_arabic: None,
            limit: 1,
            learn: Some(chosen.to_owned()),
            reply: mpsc::sync_channel(1).0,
        });
    }
}

pub fn finish(rx: &Receiver<Reply>) -> Reply {
    rx.recv_timeout(Duration::from_millis(25))
        .unwrap_or_default()
}

#[test]
fn blocked_server_does_not_block_input_forever() {
    use std::time::Instant;
    let (tx, _rx) = mpsc::sync_channel(1);
    let worker = Worker(tx);
    let pending = worker.request("sample", None, 5);
    assert!(finish(&worker.request("busy", None, 5)).is_empty());
    let begin = Instant::now();
    assert!(finish(&pending).is_empty());
    assert!(begin.elapsed() < Duration::from_millis(200));
}
