use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrtCue {
    pub index: usize,
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    pub translated: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrtOutputMode {
    OriginalOnly,
    TranslatedOnly,
    Bilingual,
}

#[derive(Debug, Clone)]
pub struct SegmentConfig {
    pub max_chars_per_line: usize,
    pub max_lines: usize,
    pub max_segment_secs: f64,
    pub pause_split_ms: u64,
}

impl Default for SegmentConfig {
    fn default() -> Self {
        Self {
            max_chars_per_line: 45,
            max_lines: 2,
            max_segment_secs: 6.0,
            pause_split_ms: 350,
        }
    }
}

#[derive(Debug, Deserialize)]
struct WhisperJsonRoot {
    #[serde(default)]
    transcription: Vec<WhisperSegment>,
}

#[derive(Debug, Deserialize)]
struct WhisperSegment {
    offsets: WhisperOffsets,
    text: String,
    #[serde(default)]
    tokens: Vec<WhisperToken>,
}

#[derive(Debug, Deserialize)]
struct WhisperOffsets {
    from: i64,
    to: i64,
}

#[derive(Debug, Deserialize)]
struct WhisperToken {
    text: String,
    #[serde(default)]
    offsets: Option<WhisperOffsets>,
    #[serde(default)]
    t_dtw: Option<i64>,
}

#[derive(Debug, Clone)]
struct TimedWord {
    text: String,
    leading_space: bool,
    start_ms: u64,
    end_ms: u64,
}

fn is_special_token(text: &str) -> bool {
    let t = text.trim();
    t.starts_with("[_") && t.ends_with(']')
}

fn is_cjk_char(c: char) -> bool {
    matches!(
        c as u32,
        0x3040..=0x30FF // Hiragana & Katakana
            | 0x4E00..=0x9FFF // CJK Unified Ideographs
            | 0x3400..=0x4DBF // CJK Extension A
            | 0xAC00..=0xD7AF // Hangul Syllables
    )
}

fn is_sentence_end(text: &str) -> bool {
    let t = text.trim_end();
    t.ends_with('.')
        || t.ends_with('?')
        || t.ends_with('!')
        || t.ends_with('。')
        || t.ends_with('？')
        || t.ends_with('！')
        || t.ends_with('…')
}

fn is_clause_break(text: &str) -> bool {
    let t = text.trim_end();
    t.ends_with(',')
        || t.ends_with(';')
        || t.ends_with(':')
        || t.ends_with('、')
        || t.ends_with('，')
}

fn is_pure_punctuation(text: &str) -> bool {
    let t = text.trim();
    !t.is_empty() && t.chars().all(|c| c.is_ascii_punctuation() || "。？！、，…—–「」『』（）".contains(c))
}

pub fn parse_whisper_json_to_cues(json_str: &str, cfg: &SegmentConfig) -> Result<Vec<SrtCue>> {
    let root: WhisperJsonRoot =
        serde_json::from_str(json_str).context("Không parse được JSON đầu ra của Whisper")?;

    let mut words: Vec<TimedWord> = Vec::new();
    let mut last_end_ms: u64 = 0;

    for seg in &root.transcription {
        let seg_from = seg.offsets.from.max(0) as u64;
        let seg_to = seg.offsets.to.max(seg.offsets.from + 50) as u64;

        let valid_tokens: Vec<&WhisperToken> = seg
            .tokens
            .iter()
            .filter(|tok| !is_special_token(&tok.text) && !tok.text.is_empty())
            .collect();

        if valid_tokens.is_empty() {
            let trimmed = seg.text.trim();
            if !trimmed.is_empty() {
                let start = seg_from.max(last_end_ms);
                let end = seg_to.max(start + 100);
                words.push(TimedWord {
                    text: trimmed.to_string(),
                    leading_space: true,
                    start_ms: start,
                    end_ms: end,
                });
                last_end_ms = end;
            }
            continue;
        }

        // Compute refined token timings using DTW (10ms ticks) when available.
        let mut token_times: Vec<(u64, u64)> = Vec::with_capacity(valid_tokens.len());
        let mut prev_tok_start = seg_from.max(last_end_ms);

        for (idx, tok) in valid_tokens.iter().enumerate() {
            let off_from = tok
                .offsets
                .as_ref()
                .map(|o| o.from.max(0) as u64)
                .unwrap_or(seg_from);
            let off_to = tok
                .offsets
                .as_ref()
                .map(|o| o.to.max(0) as u64)
                .unwrap_or(seg_to);

            let dtw_ms = tok.t_dtw.filter(|&v| v >= 0).map(|v| v as u64 * 10);

            let start = match dtw_ms {
                Some(d) => d.max(prev_tok_start).min(seg_to),
                None => off_from.max(prev_tok_start).min(seg_to),
            };

            let next_dtw_ms = valid_tokens[idx + 1..]
                .iter()
                .find_map(|nt| nt.t_dtw.filter(|&v| v >= 0).map(|v| v as u64 * 10));

            let end = match (dtw_ms, next_dtw_ms) {
                (Some(_), Some(next_d)) if next_d > start => next_d.min(seg_to.max(start + 40)),
                _ => off_to.max(start + 40).min(seg_to.max(start + 40)),
            };

            prev_tok_start = start;
            token_times.push((start, end));
        }

        for (tok, (start, end)) in valid_tokens.iter().zip(token_times.into_iter()) {
            let raw = &tok.text;
            let starts_with_space = raw.starts_with(' ') || raw.starts_with('\n');
            let cleaned = raw.trim();
            if cleaned.is_empty() {
                continue;
            }

            let is_cjk = cleaned.chars().all(is_cjk_char);

            if is_pure_punctuation(cleaned) {
                if let Some(prev) = words.last_mut() {
                    prev.text.push_str(cleaned);
                    prev.end_ms = prev.end_ms.max(end);
                } else {
                    words.push(TimedWord {
                        text: cleaned.to_string(),
                        leading_space: true,
                        start_ms: start,
                        end_ms: end,
                    });
                }
            } else if starts_with_space || words.is_empty() || is_cjk {
                words.push(TimedWord {
                    text: cleaned.to_string(),
                    leading_space: !is_cjk || starts_with_space,
                    start_ms: start,
                    end_ms: end,
                });
            } else if let Some(prev) = words.last_mut() {
                if prev.text.chars().all(is_cjk_char) {
                    words.push(TimedWord {
                        text: cleaned.to_string(),
                        leading_space: true,
                        start_ms: start,
                        end_ms: end,
                    });
                } else {
                    prev.text.push_str(cleaned);
                    prev.end_ms = prev.end_ms.max(end);
                }
            }

            if let Some(last) = words.last() {
                last_end_ms = last_end_ms.max(last.end_ms);
            }
        }
    }

    build_cues_from_words(&words, cfg)
}

fn join_words(words: &[TimedWord]) -> String {
    let mut out = String::new();
    for (i, w) in words.iter().enumerate() {
        if i > 0 && w.leading_space {
            let prev_cjk = words[i - 1].text.chars().all(is_cjk_char);
            let curr_cjk = w.text.chars().all(is_cjk_char);
            if !(prev_cjk && curr_cjk) {
                out.push(' ');
            }
        }
        out.push_str(&w.text);
    }
    out.trim().to_string()
}

fn build_cues_from_words(words: &[TimedWord], cfg: &SegmentConfig) -> Result<Vec<SrtCue>> {
    if words.is_empty() {
        return Ok(Vec::new());
    }

    let max_chars = cfg.max_chars_per_line.max(15) * cfg.max_lines.max(1);
    let max_dur_ms = (cfg.max_segment_secs.max(1.5) * 1000.0) as u64;

    let mut raw_groups: Vec<Vec<TimedWord>> = Vec::new();
    let mut buf: Vec<TimedWord> = Vec::new();

    for word in words {
        if buf.is_empty() {
            buf.push(word.clone());
            if is_sentence_end(&word.text) {
                raw_groups.push(std::mem::take(&mut buf));
            }
            continue;
        }

        let prev_end = buf.last().unwrap().end_ms;
        let gap = word.start_ms.saturating_sub(prev_end);
        let buf_start = buf.first().unwrap().start_ms;
        let projected_dur = word.end_ms.saturating_sub(buf_start);

        let mut test_buf = buf.clone();
        test_buf.push(word.clone());
        let projected_len = join_words(&test_buf).chars().count();

        if gap >= cfg.pause_split_ms {
            raw_groups.push(std::mem::take(&mut buf));
            buf.push(word.clone());
        } else if projected_len > max_chars || projected_dur > max_dur_ms {
            // Try splitting at the last clause break inside buf to keep phrasing natural.
            if let Some(comma_idx) = buf.iter().rposition(|w| is_clause_break(&w.text)) {
                if comma_idx + 1 < buf.len() && comma_idx >= 1 {
                    let remainder = buf.split_off(comma_idx + 1);
                    raw_groups.push(std::mem::take(&mut buf));
                    buf = remainder;
                } else {
                    raw_groups.push(std::mem::take(&mut buf));
                }
            } else {
                raw_groups.push(std::mem::take(&mut buf));
            }
            buf.push(word.clone());
        } else {
            buf.push(word.clone());
        }

        if is_sentence_end(&word.text) && !buf.is_empty() {
            raw_groups.push(std::mem::take(&mut buf));
        }
    }

    if !buf.is_empty() {
        raw_groups.push(buf);
    }

    let mut cues: Vec<SrtCue> = Vec::with_capacity(raw_groups.len());
    for (idx, group) in raw_groups.into_iter().enumerate() {
        let raw_text = join_words(&group);
        if raw_text.is_empty() {
            continue;
        }
        let wrapped = wrap_subtitle_lines(&raw_text, cfg.max_chars_per_line, cfg.max_lines);
        let start_ms = group.first().unwrap().start_ms;
        let end_ms = group.last().unwrap().end_ms.max(start_ms + 250);
        cues.push(SrtCue {
            index: idx + 1,
            start_ms,
            end_ms,
            text: wrapped,
            translated: None,
        });
    }

    // Enforce strictly non-overlapping and reasonable minimum cue display durations.
    for i in 0..cues.len() {
        cues[i].index = i + 1;
        let min_end = cues[i].start_ms + 450;
        if cues[i].end_ms < min_end {
            cues[i].end_ms = min_end;
        }
        if i + 1 < cues.len() && cues[i].end_ms > cues[i + 1].start_ms {
            if cues[i + 1].start_ms > cues[i].start_ms + 120 {
                cues[i].end_ms = cues[i + 1].start_ms;
            } else {
                cues[i + 1].start_ms = cues[i].end_ms;
                if cues[i + 1].end_ms <= cues[i + 1].start_ms {
                    cues[i + 1].end_ms = cues[i + 1].start_ms + 250;
                }
            }
        }
    }

    Ok(cues)
}

pub fn wrap_subtitle_lines(text: &str, max_chars_per_line: usize, max_lines: usize) -> String {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let char_count = clean.chars().count();
    if max_lines <= 1 || char_count <= max_chars_per_line {
        return clean;
    }

    let words: Vec<&str> = clean.split(' ').collect();
    if words.len() <= 1 {
        return clean;
    }

    // Balanced 2-line split near midpoint.
    let target = char_count / 2;
    let mut best_split = 1usize;
    let mut best_diff = usize::MAX;
    let mut running = 0usize;

    for (i, w) in words.iter().enumerate().take(words.len() - 1) {
        if i > 0 {
            running += 1;
        }
        running += w.chars().count();
        let diff = running.abs_diff(target);
        if diff < best_diff {
            best_diff = diff;
            best_split = i + 1;
        }
    }

    let line1 = words[..best_split].join(" ");
    let line2 = words[best_split..].join(" ");
    format!("{line1}\n{line2}")
}

pub fn format_srt_timestamp(ms: u64) -> String {
    let hours = ms / 3_600_000;
    let minutes = (ms % 3_600_000) / 60_000;
    let seconds = (ms % 60_000) / 1_000;
    let millis = ms % 1_000;
    format!("{hours:02}:{minutes:02}:{seconds:02},{millis:03}")
}

pub fn render_srt(cues: &[SrtCue], mode: SrtOutputMode, max_chars_per_line: usize) -> String {
    let mut out = String::new();
    for (i, cue) in cues.iter().enumerate() {
        let idx = i + 1;
        let body = match mode {
            SrtOutputMode::OriginalOnly => cue.text.clone(),
            SrtOutputMode::TranslatedOnly => {
                let t = cue
                    .translated
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(&cue.text);
                wrap_subtitle_lines(t, max_chars_per_line, 2)
            }
            SrtOutputMode::Bilingual => {
                let orig = cue.text.replace('\n', " ");
                if let Some(tr) = cue.translated.as_deref().filter(|s| !s.trim().is_empty()) {
                    let tr_clean = tr.replace('\n', " ");
                    format!("{tr_clean}\n{orig}")
                } else {
                    cue.text.clone()
                }
            }
        };

        out.push_str(&format!(
            "{idx}\n{} --> {}\n{body}\n\n",
            format_srt_timestamp(cue.start_ms),
            format_srt_timestamp(cue.end_ms)
        ));
    }
    out
}

pub fn write_srt_file(path: &Path, content: &str) -> Result<()> {
    // Write UTF-8 with BOM so Windows players (MPC-HC, PotPlayer, VLC) never mis-detect Vietnamese encoding.
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(content.as_bytes());
    fs::write(path, bytes).with_context(|| format!("Không thể ghi file SRT: {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dtw_and_filters_special_tokens() {
        let json = r#"{
          "transcription": [
            {
              "offsets": { "from": 0, "to": 2500 },
              "text": " Hello world. How are you?",
              "tokens": [
                { "text": "[_BEG_]", "offsets": { "from": 0, "to": 0 }, "t_dtw": -1 },
                { "text": " Hello", "offsets": { "from": 0, "to": 600 }, "t_dtw": 15 },
                { "text": " world", "offsets": { "from": 600, "to": 1200 }, "t_dtw": 55 },
                { "text": ".", "offsets": { "from": 1200, "to": 1250 }, "t_dtw": 110 },
                { "text": " How", "offsets": { "from": 1300, "to": 1700 }, "t_dtw": 170 },
                { "text": " are", "offsets": { "from": 1700, "to": 2000 }, "t_dtw": 195 },
                { "text": " you", "offsets": { "from": 2000, "to": 2400 }, "t_dtw": 220 },
                { "text": "?", "offsets": { "from": 2400, "to": 2500 }, "t_dtw": 240 },
                { "text": "[_EOT_]", "offsets": { "from": 2500, "to": 2500 }, "t_dtw": -1 }
              ]
            }
          ]
        }"#;

        let cues = parse_whisper_json_to_cues(json, &SegmentConfig::default()).unwrap();
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].text, "Hello world.");
        assert_eq!(cues[0].start_ms, 150);
        assert_eq!(cues[0].end_ms, 1700);
        assert_eq!(cues[1].text, "How are you?");
        assert_eq!(cues[1].start_ms, 1700);
        assert!(cues[0].end_ms <= cues[1].start_ms);
    }

    #[test]
    fn falls_back_when_dtw_missing_and_splits_on_pause() {
        let json = r#"{
          "transcription": [
            {
              "offsets": { "from": 100, "to": 4000 },
              "text": " First part second part",
              "tokens": [
                { "text": " First", "offsets": { "from": 100, "to": 500 }, "t_dtw": -1 },
                { "text": " part", "offsets": { "from": 500, "to": 900 }, "t_dtw": -1 },
                { "text": " second", "offsets": { "from": 2000, "to": 2500 }, "t_dtw": -1 },
                { "text": " part", "offsets": { "from": 2500, "to": 3000 }, "t_dtw": -1 }
              ]
            }
          ]
        }"#;

        let cues = parse_whisper_json_to_cues(json, &SegmentConfig::default()).unwrap();
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].text, "First part");
        assert_eq!(cues[1].text, "second part");
        assert!(cues[0].end_ms <= cues[1].start_ms);
    }

    #[test]
    fn renders_single_and_bilingual_srt_properly() {
        let cues = vec![SrtCue {
            index: 1,
            start_ms: 3_723_456,
            end_ms: 3_725_000,
            text: "Hello world".to_string(),
            translated: Some("Xin chào thế giới".to_string()),
        }];

        let vi = render_srt(&cues, SrtOutputMode::TranslatedOnly, 45);
        assert!(vi.contains("01:02:03,456 --> 01:02:05,000"));
        assert!(vi.contains("Xin chào thế giới"));
        assert!(!vi.contains("Hello world"));

        let bi = render_srt(&cues, SrtOutputMode::Bilingual, 45);
        assert!(bi.contains("Xin chào thế giới\nHello world"));
    }
}
