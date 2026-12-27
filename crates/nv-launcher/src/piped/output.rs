//! Forward each read to the window and notify the callback only for complete lines.

use crate::session::{self, Event};
use std::io::Read;

/// Sends what `pipe` gives to the window, a piece at a time as it comes, and each whole line to
/// `on_line`.
pub(super) fn forward(mut pipe: Box<dyn Read + Send>, on_line: fn(&str)) {
    let mut buffer = [0u8; 4096];
    let mut line = Vec::new();
    loop {
        let n = match pipe.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        session::send(Event::Output(
            String::from_utf8_lossy(&buffer[..n]).into_owned(),
        ));
        for &b in &buffer[..n] {
            if b == b'\n' {
                on_line(&String::from_utf8_lossy(&line));
                line.clear();
            } else {
                line.push(b);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{forward, session, Event, Read};

    #[test]
    fn split_utf8_is_lossy_per_chunk_but_complete_lines_keep_cr() {
        if std::env::var_os("MCI_FORWARD_TEST").is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", std::thread::current().name().unwrap()])
                .env("MCI_FORWARD_TEST", "1")
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(stdout.contains("test result: ok. 1 passed;"), "{stdout}");
            return;
        }
        use std::sync::Mutex;
        static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());
        struct Pipe(usize, bool);
        impl Read for Pipe {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                let chunks: &[&[u8]] = &[b"\xc3", b"\xa9\r", b"\n", b"\ntail"];
                let Some(chunk) = chunks.get(self.0) else {
                    return if self.1 {
                        Err(std::io::Error::other("end"))
                    } else {
                        Ok(0)
                    };
                };
                self.0 += 1;
                buf[..chunk.len()].copy_from_slice(chunk);
                Ok(chunk.len())
            }
        }
        for error in [false, true] {
            let (tx, rx) = std::sync::mpsc::channel();
            session::connect(move |event| match event {
                Event::Output(chunk) => tx.send(chunk).is_ok(),
                _ => false,
            });
            forward(Box::new(Pipe(0, error)), |line| {
                LINES.lock().unwrap().push(line.into())
            });
            assert_eq!(
                rx.try_iter().collect::<Vec<_>>(),
                ["�", "�\r", "\n", "\ntail"]
            );
            assert_eq!(std::mem::take(&mut *LINES.lock().unwrap()), ["é\r", ""]);
        }
    }
}
