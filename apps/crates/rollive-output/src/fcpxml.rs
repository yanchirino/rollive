use std::fmt::Write;
use std::path::Path;

use crate::fcp_project::FcpProject;
use crate::library::PROGRAM_STEM;

const VERSION: &str = "1.10";
const FORMAT_ID: &str = "r1";

fn time(ms: i64) -> String {
    format!("{ms}/1000s")
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn file_url(path: &Path) -> String {
    format!(
        "file://{}",
        escape(&path.to_string_lossy().replace(' ', "%20"))
    )
}

/// Final Cut Pro XML: program cut at every scene change, ISO files on lanes above, markers kept.
pub fn fcpxml(project: &FcpProject) -> String {
    let duration = time(project.duration_ms);
    let mut xml = String::new();
    let _ = writeln!(
        xml,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE fcpxml>"
    );
    let _ = writeln!(xml, "<fcpxml version=\"{VERSION}\">\n  <resources>");
    let _ = writeln!(
        xml,
        "    <format id=\"{FORMAT_ID}\" frameDuration=\"{}\" width=\"{}\" height=\"{}\"/>",
        frame(project),
        project.width,
        project.height
    );
    let assets = std::iter::once((PROGRAM_STEM, &project.program)).chain(
        project
            .isos
            .iter()
            .map(|(name, path)| (name.as_str(), path)),
    );
    for (index, (name, path)) in assets.enumerate() {
        let _ = writeln!(
            xml,
            "    <asset id=\"a{index}\" name=\"{}\" start=\"0s\" duration=\"{duration}\" hasVideo=\"1\" hasAudio=\"1\" format=\"{FORMAT_ID}\">\n      <media-rep kind=\"original-media\" src=\"{}\"/>\n    </asset>",
            escape(name),
            file_url(path)
        );
    }
    let name = escape(&project.name);
    let _ = writeln!(
        xml,
        "  </resources>\n  <library>\n    <event name=\"{name}\">"
    );
    let _ = writeln!(
        xml,
        "      <project name=\"{name}\">\n        <sequence format=\"{FORMAT_ID}\" duration=\"{duration}\">\n          <spine>"
    );
    let starts: Vec<i64> = std::iter::once(0)
        .chain(
            project
                .cuts
                .iter()
                .map(|c| c.at_ms)
                .filter(|ms| *ms > 0 && *ms < project.duration_ms),
        )
        .collect();
    for (i, start) in starts.iter().enumerate() {
        let end = starts.get(i + 1).copied().unwrap_or(project.duration_ms);
        let scene = project
            .cuts
            .iter()
            .rev()
            .find(|c| c.at_ms <= *start)
            .map_or(PROGRAM_STEM, |c| c.title.as_str());
        let _ = writeln!(
            xml,
            "            <asset-clip ref=\"a0\" name=\"{}\" offset=\"{}\" start=\"{}\" duration=\"{}\">",
            escape(scene),
            time(*start),
            time(*start),
            time(end - start)
        );
        if i == 0 {
            for (lane, _) in project.isos.iter().enumerate() {
                let _ = writeln!(
                    xml,
                    "              <asset-clip ref=\"a{}\" lane=\"{}\" offset=\"0s\" start=\"0s\" duration=\"{duration}\"/>",
                    lane + 1,
                    lane + 1
                );
            }
        }
        for marker in project
            .markers
            .iter()
            .filter(|m| m.at_ms >= *start && m.at_ms < end)
        {
            let _ = writeln!(
                xml,
                "              <marker start=\"{}\" duration=\"{}\" value=\"{}\"/>",
                time(marker.at_ms),
                frame(project),
                escape(&marker.title)
            );
        }
        let _ = writeln!(xml, "            </asset-clip>");
    }
    let _ = writeln!(
        xml,
        "          </spine>\n        </sequence>\n      </project>\n    </event>\n  </library>\n</fcpxml>"
    );
    xml
}

/// One frame as a rational time, e.g. `1001/30000s`.
fn frame(project: &FcpProject) -> String {
    let rate = project.rate.sanitized();
    format!("{}/{}s", rate.den, rate.num)
}
