use std::{env, fmt::Write as _, fs, io, path::PathBuf};

struct Section {
    title: &'static str,
    entries: &'static [Entry],
}

struct Entry {
    heading: &'static str,
    lines: &'static [&'static str],
}

struct Resume {
    name: &'static str,
    role: &'static str,
    contact: &'static [&'static str],
    sections: &'static [Section],
}

const RESUME: Resume = Resume {
    name: "Pablo Costa",
    role: "Python / Applied AI Engineer",
    contact: &[
        "Joao Pessoa, Brazil (UTC-3)",
        "https://pablocosta.dev",
        "https://github.com/92pablocosta",
    ],
    sections: &[
        Section {
            title: "Profile",
            entries: &[Entry {
                heading: "",
                lines: &["Python developer focused on backend engineering, applied AI and automation. Build LLM-integrated workflows with REST APIs, structured outputs, persistent state and deterministic safeguards. Fluent English after four years living and working in Australia."],
            }],
        },
        Section {
            title: "Experience",
            entries: &[
                Entry {
                    heading: "Independent Backend Developer & AI Automation Engineer | Feb 2026 - Present",
                    lines: &["Build, deploy and maintain backend integrations and AI automation for client workflows. Founded W34 Technology Studio in Oct 2026."],
                },
                Entry {
                    heading: "DentBot | AI customer-service automation | Dec 2025 - Present",
                    lines: &[
                        "Built and operate a production dental-clinic WhatsApp workflow using LLM APIs, Chatwoot, n8n, PostgreSQL and Redis.",
                        "Implemented structured outputs, deterministic routing, conversation state, message debouncing and human handoff.",
                    ],
                },
                Entry {
                    heading: "TRT2/PJe | Legal process automation | Apr - Jun 2026",
                    lines: &[
                        "Delivered a Python pipeline with REST ingestion, SQLite, explainable filtering, deduplication and Excel exports for a Brazilian law firm.",
                        "Validated with 93 automated tests; reduced the review surface by over 96% on representative full-day datasets.",
                    ],
                },
            ],
        },
        Section {
            title: "Selected Projects",
            entries: &[
                Entry {
                    heading: "DentBot Core",
                    lines: &["FastAPI backend modernization with typed contracts and deterministic business rules."],
                },
                Entry {
                    heading: "RAG Interactive",
                    lines: &["Educational demonstration of chunking, embeddings, cosine similarity and retrieval."],
                },
                Entry {
                    heading: "TokenRouter",
                    lines: &["Python prototype for deterministic model-tier routing through OpenRouter."],
                },
            ],
        },
        Section {
            title: "Technical Skills",
            entries: &[Entry {
                heading: "",
                lines: &[
                    "Python, FastAPI, Flask, Pydantic, pytest, REST APIs, webhooks, SQL, PostgreSQL, SQLite, Redis, Docker Compose, Linux, Traefik, Git, LLM APIs, n8n, Chatwoot.",
                ],
            }],
        },
        Section {
            title: "Education & Languages",
            entries: &[Entry {
                heading: "Technology Degree in Internet Systems | UNIESP | Jul 2026",
                lines: &[
                    "IBM Generative AI for Software Developers (specialization).",
                    "Portuguese: native | English: fluent professional proficiency.",
                ],
            }],
        },
    ],
};

fn markdown(resume: &Resume) -> String {
    let mut out = format!(
        "# {}\n\n**{}**\n\n{}\n",
        resume.name,
        resume.role,
        resume.contact.join(" | ")
    );
    for section in resume.sections {
        writeln!(out, "\n## {}\n", section.title).unwrap();
        for entry in section.entries {
            if !entry.heading.is_empty() {
                writeln!(out, "**{}**\n", entry.heading).unwrap();
            }
            for line in entry.lines {
                if entry.heading.is_empty() {
                    writeln!(out, "{}\n", line).unwrap();
                } else {
                    writeln!(out, "- {}", line).unwrap();
                }
            }
            if !entry.heading.is_empty() {
                out.push('\n');
            }
        }
    }
    out
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn html(resume: &Resume) -> String {
    let mut out = String::from(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Pablo Costa | Resume</title>
<style>
:root{color-scheme:light}*{box-sizing:border-box}
body{margin:0;background:#f0f2f5;color:#172336;font:15px/1.45 Arial,sans-serif}
main{background:white;max-width:850px;margin:32px auto;padding:48px 56px;border:1px solid #dce3eb;border-radius:8px}
h1{font-size:34px;line-height:1.1;margin:0;color:#10243b} header p{font-size:17px;color:#365b76;margin:6px 0}
nav{font-size:13px;margin-top:12px;display:flex;flex-wrap:wrap;gap:5px 14px} a{color:#15577b;overflow-wrap:anywhere}
h2{font-size:14px;text-transform:uppercase;letter-spacing:1.1px;color:#175a78;border-bottom:1px solid #cbd9e0;margin:20px 0 8px;padding-bottom:4px}
h3{font-size:14px;margin:9px 0 2px}p{margin:4px 0}ul{margin:3px 0 7px;padding-left:18px}li{margin:2px 0}
@media(max-width:600px){main{margin:0;padding:24px;border:0;border-radius:0}}
@page{size:A4;margin:14mm}
@media print{body{background:white;font-size:10pt;line-height:1.3}main{border:0;margin:0;padding:0;max-width:none}h1{font-size:25pt}header p{font-size:12pt}nav{font-size:9pt}h2{margin:13px 0 5px}h3{font-size:10pt}section{break-inside:avoid}}
</style></head><body><main>"#,
    );
    writeln!(
        out,
        "<header><h1>{}</h1><p>{}</p><nav aria-label=\"Contact\">",
        escape_html(resume.name),
        escape_html(resume.role)
    )
    .unwrap();
    for contact in resume.contact {
        let safe = escape_html(contact);
        if contact.starts_with("https://") {
            writeln!(out, "<a href=\"{safe}\">{safe}</a>").unwrap();
        } else {
            writeln!(out, "<span>{safe}</span>").unwrap();
        }
    }
    out.push_str("</nav></header>\n");
    for section in resume.sections {
        writeln!(out, "<section><h2>{}</h2>", escape_html(section.title)).unwrap();
        for entry in section.entries {
            if entry.heading.is_empty() {
                for line in entry.lines {
                    writeln!(out, "<p>{}</p>", escape_html(line)).unwrap();
                }
            } else {
                writeln!(out, "<h3>{}</h3><ul>", escape_html(entry.heading)).unwrap();
                for line in entry.lines {
                    writeln!(out, "<li>{}</li>", escape_html(line)).unwrap();
                }
                out.push_str("</ul>\n");
            }
        }
        out.push_str("</section>\n");
    }
    out.push_str("</main></body></html>\n");
    out
}

// A minimal one-page PDF writer using only the standard library.
// Courier's fixed glyph width makes wrapping deterministic.
fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in s.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn pdf_text(stream: &mut String, font: &str, size: f32, x: f32, y: f32, s: &str) {
    assert!(s.is_ascii(), "PDF renderer currently supports ASCII only");
    let escaped = s
        .replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)");
    writeln!(
        stream,
        "BT /{font} {size} Tf 1 0 0 1 {x} {y} Tm ({escaped}) Tj ET"
    )
    .unwrap();
}

fn pdf(resume: &Resume) -> Vec<u8> {
    let mut stream = String::from("0.10 0.16 0.24 rg\n");
    pdf_text(&mut stream, "F2", 26.0, 42.0, 790.0, resume.name);
    pdf_text(&mut stream, "F2", 13.0, 42.0, 768.0, resume.role);
    pdf_text(&mut stream, "F1", 9.0, 42.0, 751.0, resume.contact[0]);
    pdf_text(
        &mut stream,
        "F1",
        9.0,
        42.0,
        738.0,
        &resume.contact[1..].join(" | "),
    );
    let mut y = 714.0;
    for section in resume.sections {
        stream.push_str("0.08 0.34 0.46 rg\n");
        pdf_text(
            &mut stream,
            "F2",
            11.0,
            42.0,
            y,
            &section.title.to_uppercase(),
        );
        writeln!(
            stream,
            "0.76 0.82 0.85 RG 0.6 w 42 {} m 553 {} l S",
            y - 4.0,
            y - 4.0
        )
        .unwrap();
        y -= 16.0;
        stream.push_str("0.10 0.16 0.24 rg\n");
        for entry in section.entries {
            if !entry.heading.is_empty() {
                for line in wrap(entry.heading, 84) {
                    pdf_text(&mut stream, "F3", 10.0, 42.0, y, &line);
                    y -= 13.5;
                }
            }
            for line in entry.lines {
                let prefix = if entry.heading.is_empty() { "" } else { "- " };
                for (i, wrapped) in wrap(line, 82).iter().enumerate() {
                    let prefix = if i == 0 {
                        prefix
                    } else if entry.heading.is_empty() {
                        ""
                    } else {
                        "  "
                    };
                    pdf_text(
                        &mut stream,
                        "F1",
                        10.0,
                        42.0,
                        y,
                        &format!("{prefix}{wrapped}"),
                    );
                    y -= 13.5;
                }
            }
            y -= 5.0;
        }
        y -= 7.0;
    }
    assert!(
        y > 35.0,
        "Resume exceeds one page; shorten the text or implement pagination."
    );
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 4 0 R /F2 5 0 R /F3 6 0 R >> >> /Contents 7 0 R >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Courier-Bold >>".to_string(),
        format!("<< /Length {} >>\nstream\n{}endstream", stream.len(), stream),
    ];
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = vec![0];
    for (i, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        writeln!(out, "{} 0 obj\n{}\nendobj", i + 1, object).unwrap();
    }
    let xref = out.len();
    writeln!(out, "xref\n0 {}\n0000000000 65535 f ", offsets.len()).unwrap();
    for offset in offsets.iter().skip(1) {
        writeln!(out, "{offset:010} 00000 n ").unwrap();
    }
    writeln!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF",
        offsets.len()
    )
    .unwrap();
    out.into_bytes()
}

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let output = match args.next() {
        Some(arg) if arg == "--help" || arg == "-h" => {
            println!("Usage: resume-rs [output-directory]\nGenerates resume.pdf, resume.html and resume.md.");
            return Ok(());
        }
        Some(arg) => PathBuf::from(arg),
        None => PathBuf::from("dist"),
    };
    if args.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Expected at most one output directory.",
        ));
    }
    // Render all formats before writing any files.
    let pdf_bytes = pdf(&RESUME);
    fs::create_dir_all(&output)?;
    fs::write(output.join("resume.pdf"), pdf_bytes)?;
    fs::write(output.join("resume.html"), html(&RESUME))?;
    fs::write(output.join("resume.md"), markdown(&RESUME))?;
    println!("Resume compiled successfully: {}", output.display());
    println!("Job offers remain an experimental feature.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_contain_real_resume_content() {
        let md = markdown(&RESUME);
        let web = html(&RESUME);
        let document = String::from_utf8(pdf(&RESUME)).unwrap();
        for format in [&md, &web, &document] {
            for expected in [
                "Pablo Costa",
                "DentBot",
                "TRT2/PJe",
                "UNIESP",
                "93 automated tests",
            ] {
                assert!(format.contains(expected), "missing {expected}");
            }
            assert!(!format.contains("experimental feature"));
        }
    }

    #[test]
    fn pdf_has_valid_xref_offsets() {
        let text = String::from_utf8(pdf(&RESUME)).unwrap();
        let start: usize = text
            .split("startxref\n")
            .nth(1)
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(text[start..].starts_with("xref\n"));
        for (i, line) in text[start..].lines().skip(3).take(7).enumerate() {
            let offset: usize = line[..10].parse().unwrap();
            assert!(text[offset..].starts_with(&format!("{} 0 obj", i + 1)));
        }
    }

    #[test]
    fn escaping_and_wrapping() {
        assert_eq!(escape_html("<a & \"b\">"), "&lt;a &amp; &quot;b&quot;&gt;");
        assert_eq!(wrap("alpha beta gamma", 10), vec!["alpha beta", "gamma"]);
    }
}
