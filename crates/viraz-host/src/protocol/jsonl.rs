use std::{
    error::Error,
    fmt,
    io::{self, BufRead, Write},
};

/// Read one newline-terminated UTF-8 frame.
///
/// The caller supplies the maximum number of wire bytes allowed in a single
/// frame, including its newline delimiter. A final unterminated frame is
/// rejected rather than being silently accepted. The returned string is
/// opaque: JSON parsing and Nodecode message semantics belong to a later RPC
/// adapter.
///
/// A clean EOF between frames returns `Ok(None)`.
pub fn read_frame<R: BufRead>(
    reader: &mut R,
    max_bytes: usize,
) -> Result<Option<String>, FrameError> {
    let mut frame = Vec::new();

    loop {
        let (consumed, complete) = {
            let available = reader.fill_buf().map_err(FrameError::Io)?;

            if available.is_empty() {
                return if frame.is_empty() {
                    Ok(None)
                } else {
                    Err(FrameError::UnterminatedFrame)
                };
            }

            let newline = available.iter().position(|byte| *byte == b'\n');
            let count = match newline {
                Some(index) => index + 1,
                None => available.len(),
            };

            if frame.len().saturating_add(count) > max_bytes {
                return Err(FrameError::FrameTooLarge { max_bytes });
            }

            frame.extend_from_slice(&available[..count]);
            (count, newline.is_some())
        };

        reader.consume(consumed);

        if complete {
            break;
        }
    }

    // The delimiter was observed above, so this pop is guaranteed.
    let _ = frame.pop();

    // Accept CRLF input while exposing a delimiter-free payload to callers.
    if frame.last() == Some(&b'\r') {
        let _ = frame.pop();
    }

    if frame.is_empty() || frame.iter().all(u8::is_ascii_whitespace) {
        return Err(FrameError::EmptyFrame);
    }

    String::from_utf8(frame)
        .map(Some)
        .map_err(|_| FrameError::InvalidUtf8)
}

/// Write exactly one bounded UTF-8 frame and flush it.
///
/// The byte limit includes the appended newline. Embedded CR/LF characters
/// are rejected so a caller cannot accidentally split one logical message
/// into multiple transport frames.
pub fn write_frame<W: Write>(
    writer: &mut W,
    frame: &str,
    max_bytes: usize,
) -> Result<(), FrameError> {
    if frame.trim().is_empty() {
        return Err(FrameError::EmptyFrame);
    }

    if frame
        .as_bytes()
        .iter()
        .any(|byte| *byte == b'\n' || *byte == b'\r')
    {
        return Err(FrameError::EmbeddedLineBreak);
    }

    if frame.len().saturating_add(1) > max_bytes {
        return Err(FrameError::FrameTooLarge { max_bytes });
    }

    writer.write_all(frame.as_bytes()).map_err(FrameError::Io)?;
    writer.write_all(b"\n").map_err(FrameError::Io)?;
    writer.flush().map_err(FrameError::Io)?;

    Ok(())
}

/// Errors returned by the bounded JSON-lines framing helpers.
#[derive(Debug)]
pub enum FrameError {
    /// An underlying reader or writer failed.
    Io(io::Error),
    /// The frame exceeded the caller-supplied wire-byte limit.
    FrameTooLarge { max_bytes: usize },
    /// The stream ended before the required newline delimiter.
    UnterminatedFrame,
    /// The frame was empty or contained only whitespace.
    EmptyFrame,
    /// The frame payload was not valid UTF-8.
    InvalidUtf8,
    /// An outbound payload contained an embedded CR or LF.
    EmbeddedLineBreak,
}

impl fmt::Display for FrameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "frame I/O failed: {error}"),
            Self::FrameTooLarge { max_bytes } => {
                write!(formatter, "frame exceeds the {max_bytes}-byte limit")
            }
            Self::UnterminatedFrame => {
                formatter.write_str("stream ended before the frame delimiter")
            }
            Self::EmptyFrame => formatter.write_str("empty frames are not allowed"),
            Self::InvalidUtf8 => formatter.write_str("frame payload is not valid UTF-8"),
            Self::EmbeddedLineBreak => {
                formatter.write_str("outbound frame contains an embedded CR or LF")
            }
        }
    }
}

impl Error for FrameError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, Cursor};

    use super::{FrameError, read_frame, write_frame};

    #[test]
    fn reads_multiple_frames_and_accepts_crlf() {
        let input = b"{\"id\":1}\n{\"id\":2}\r\n";
        let mut reader = BufReader::new(Cursor::new(input));

        assert_eq!(
            read_frame(&mut reader, 32).unwrap().as_deref(),
            Some("{\"id\":1}")
        );
        assert_eq!(
            read_frame(&mut reader, 32).unwrap().as_deref(),
            Some("{\"id\":2}")
        );
        assert_eq!(read_frame(&mut reader, 32).unwrap(), None);
    }

    #[test]
    fn rejects_an_unterminated_final_frame() {
        let mut reader = BufReader::new(Cursor::new(b"partial"));

        assert!(matches!(
            read_frame(&mut reader, 32),
            Err(FrameError::UnterminatedFrame)
        ));
    }

    #[test]
    fn rejects_empty_frames() {
        let mut reader = BufReader::new(Cursor::new(b"   \n"));

        assert!(matches!(
            read_frame(&mut reader, 32),
            Err(FrameError::EmptyFrame)
        ));
    }

    #[test]
    fn enforces_the_inbound_wire_limit() {
        let mut reader = BufReader::new(Cursor::new(b"1234\n"));

        assert!(matches!(
            read_frame(&mut reader, 4),
            Err(FrameError::FrameTooLarge { max_bytes: 4 })
        ));
    }

    #[test]
    fn rejects_invalid_utf8() {
        let mut reader = BufReader::new(Cursor::new(b"\xff\n"));

        assert!(matches!(
            read_frame(&mut reader, 32),
            Err(FrameError::InvalidUtf8)
        ));
    }

    #[test]
    fn writes_one_delimited_frame() {
        let mut output = Vec::new();

        write_frame(&mut output, "{\"type\":\"ping\"}", 64).unwrap();

        assert_eq!(output, b"{\"type\":\"ping\"}\n");
    }

    #[test]
    fn accepts_a_frame_at_the_exact_wire_limit() {
        let mut reader = BufReader::new(Cursor::new(b"ok\n"));
        assert_eq!(read_frame(&mut reader, 3).unwrap().as_deref(), Some("ok"));

        let mut output = Vec::new();
        write_frame(&mut output, "ok", 3).unwrap();
        assert_eq!(output, b"ok\n");
    }

    #[test]
    fn rejects_embedded_newlines_on_write() {
        let mut output = Vec::new();

        assert!(matches!(
            write_frame(&mut output, "first\nsecond", 64),
            Err(FrameError::EmbeddedLineBreak)
        ));
        assert!(output.is_empty());
    }

    #[test]
    fn enforces_the_outbound_wire_limit() {
        let mut output = Vec::new();

        assert!(matches!(
            write_frame(&mut output, "1234", 4),
            Err(FrameError::FrameTooLarge { max_bytes: 4 })
        ));
        assert!(output.is_empty());
    }
}
