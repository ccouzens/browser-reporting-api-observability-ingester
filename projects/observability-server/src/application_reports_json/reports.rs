use super::Report;
use serde::{Deserialize, Serialize};
use serde_with::{OneOrMany, formats::PreferMany, serde_as};

#[serde_as]
#[derive(Debug, Deserialize, Serialize)]
pub struct Reports(
    // Safari 26 sends reports individually without the wrapping array. Whilst
    // not spec conforming, we should be compatible with it.
    #[serde_as(as = "OneOrMany<_, PreferMany>")] Vec<Report>,
);

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs::{self, File},
        io::BufReader,
        path::{Path, PathBuf},
    };

    #[derive(Debug, Deserialize, Serialize)]
    pub struct ExampleReport {
        body: Reports,
    }

    fn collect_json_files(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                collect_json_files(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("json") {
                out.push(path);
            }
        }
    }

    #[test]
    fn it_parses_captured_examples() {
        let mut files = Vec::new();
        collect_json_files(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../example-reports/"),
            &mut files,
        );
        assert!(!files.is_empty(), "expected at least one example report");
        for path in files {
            let parsed_body = &serde_json::from_reader::<_, ExampleReport>(BufReader::new(
                File::open(&path).unwrap(),
            ))
            .unwrap()
            .body;
            assert!(
                !parsed_body.0.is_empty(),
                "expected at least one report in {}",
                path.display()
            );
            for (i, report) in parsed_body.0.iter().enumerate() {
                if let super::super::ReportBody::UnknownViolation { r#type, body } = report.body() {
                    panic!(
                        "report #{i} in {} parsed as UnknownViolation (type={type:?}, body={body})",
                        path.display()
                    );
                }
            }
            println!("{:#?}", parsed_body);

            println!("{}", serde_json::to_string_pretty(parsed_body).unwrap());
        }
    }
}
