use std::fs;
use std::path::Path;

pub fn read_file(path: &Path) -> Result<Vec<String>, String> {
    let file_content =
        fs::read_to_string(path).map_err(|_| format!("Cannot read file: {}", path.display()))?;
    let lines: Vec<String> = file_content.lines().map(|x| x.to_string()).collect();
    Ok(lines)
}

pub fn write_file(path: &Path, lines: &[String]) -> Result<(), String> {
    let eoln = "\n";
    fs::write(path, lines.join(eoln))
        .map_err(|_| format!("cannot write lines to the file: {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn read_file_returns_one_string_per_line_without_trailing_newline() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("lines.txt");
        fs::write(&path, "alpha\nbeta\n").unwrap();

        assert_eq!(
            vec!["alpha".to_string(), "beta".to_string()],
            read_file(&path).unwrap()
        );
    }

    #[test]
    fn read_file_missing_path_is_an_error_naming_the_path() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("missing.txt");

        assert_eq!(
            format!("Cannot read file: {}", path.display()),
            read_file(&path).unwrap_err()
        );
    }

    #[test]
    fn write_file_joins_lines_without_trailing_newline() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("out.txt");
        let lines = ["alpha".to_string(), "beta".to_string()];

        write_file(&path, &lines).unwrap();

        assert_eq!(b"alpha\nbeta", fs::read(&path).unwrap().as_slice());
    }

    #[test]
    fn write_file_unwritable_path_is_an_error_naming_the_path() {
        let dir = tempdir().unwrap();
        // A missing directory fails the write on every platform, unlike a
        // read-only directory, which Windows ignores.
        let path = dir.path().join("no-such-dir").join("out.txt");

        assert_eq!(
            format!("cannot write lines to the file: {}", path.display()),
            write_file(&path, &["alpha".to_string()]).unwrap_err()
        );
    }
}
