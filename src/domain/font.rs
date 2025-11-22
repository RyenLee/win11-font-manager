use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Font {
    pub family: String,
    pub path: PathBuf,
}
