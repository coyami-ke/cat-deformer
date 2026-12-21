use std::{path::PathBuf, sync::Arc};

pub struct ImageAsset {
    pub id: u32,
    pub path: Option<PathBuf>,
    pub width: u32,
    pub height: u32,
    pub rgba: Arc<[u8]>,
}
