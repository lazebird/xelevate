use std::io::{BufRead, BufReader, Write};
use std::path::Path;

const ENV_FILE_PATH: &str = "/tmp/fltk-privesc.env";

pub fn save_env_to_file(vars: &[(String, String)]) {
    if let Ok(mut file) = std::fs::File::create(ENV_FILE_PATH) {
        for (k, v) in vars {
            let _ = writeln!(file, "{}={}", k, v);
        }
    }
}

pub fn load_env_from_file() {
    let path = Path::new(ENV_FILE_PATH);
    if let Ok(file) = std::fs::File::open(path) {
        let reader = BufReader::new(file);
        for line in reader.lines().flatten() {
            if let Some((k, v)) = line.split_once('=') {
                std::env::set_var(k, v);
            }
        }
        let _ = std::fs::remove_file(path);
    }
}
