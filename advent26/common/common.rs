use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

/// Reads one number per line from a file, skipping empty lines.
/// Lines that do not parse are reported on stderr and skipped.
pub fn read_numbers_from_file<P: AsRef<Path>>(path: P) -> io::Result<Vec<u64>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let numbers: Vec<u64> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            line.parse::<u64>()
                .map_err(|e| eprintln!("Warning: Could not parse '{line}': {e}"))
                .ok()
        })
        .collect();

    Ok(numbers)
}

/// Reads all lines of a file as trimmed, non-empty strings.
pub fn read_lines_from_file<P: AsRef<Path>>(path: P) -> io::Result<Vec<String>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    Ok(reader
        .lines()
        .map_while(Result::ok)
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect())
}

pub fn read_first_line<P: AsRef<Path>>(path: P) -> io::Result<String> {
    read_lines_from_file(path).map(|x| x[0].clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_file(content: &str, suffix: &str) -> io::Result<std::path::PathBuf> {
        let mut path = std::env::temp_dir();
        path.push(format!("advent26_test_{suffix}_{}", std::process::id()));
        let mut f = File::create(&path)?;
        f.write_all(content.as_bytes())?;
        Ok(path)
    }

    #[test]
    fn reads_numbers_and_skips_empty_lines() -> io::Result<()> {
        let path = temp_file("1\n\n  2  \nthree\n3\n", "numbers")?;
        let numbers = read_numbers_from_file(&path)?;
        std::fs::remove_file(&path)?;
        assert_eq!(numbers, vec![1, 2, 3]);
        Ok(())
    }

    #[test]
    fn reads_nonempty_lines() -> io::Result<()> {
        let path = temp_file("roygbv\n\nhello\n", "lines")?;
        let lines = read_lines_from_file(&path)?;
        std::fs::remove_file(&path)?;
        assert_eq!(lines, vec!["roygbv", "hello"]);
        Ok(())
    }
}
