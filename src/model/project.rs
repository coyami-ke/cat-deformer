use std::{
    fmt,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::model::{AnimationTimeline, KeyFrame, Mesh2D};

pub const MESH2D_DEFAULT_GRID: u32 = 16;

#[derive(Debug)]
pub enum ProjectError {
    MissingParentDirectory(PathBuf),
    MissingFileName(PathBuf),
    MissingFileStem(PathBuf),
    InvalidUtf8Path(PathBuf),
    SourceImageNotFound(PathBuf),
    ReadImageFailed {
        path: PathBuf,
        source: io::Error,
    },
    DecodeImageFailed {
        path: PathBuf,
        source: image::ImageError,
    },
    CopyImageFailed {
        from: PathBuf,
        to: PathBuf,
        source: io::Error,
    },
}

impl fmt::Display for ProjectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingParentDirectory(path) => {
                write!(
                    f,
                    "could not determine parent directory for {}",
                    path.display()
                )
            }
            Self::MissingFileName(path) => {
                write!(f, "path does not contain a file name: {}", path.display())
            }
            Self::MissingFileStem(path) => {
                write!(f, "path does not contain a file stem: {}", path.display())
            }
            Self::InvalidUtf8Path(path) => {
                write!(f, "path is not valid UTF-8: {}", path.display())
            }
            Self::SourceImageNotFound(path) => {
                write!(f, "source image does not exist: {}", path.display())
            }
            Self::CopyImageFailed { from, to, source } => {
                write!(
                    f,
                    "failed to copy image from {} to {}: {source}",
                    from.display(),
                    to.display()
                )
            }
            Self::DecodeImageFailed { path, source } => {
                write!(
                    f,
                    "failed to decode image from {}",
                    path.to_str().unwrap_or_default()
                )
            }
            Self::ReadImageFailed { path, source } => {
                write!(
                    f,
                    "failed to read image from {}",
                    path.to_str().unwrap_or_default()
                )
            }
        }
    }
}

impl std::error::Error for ProjectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::CopyImageFailed { source, .. } => Some(source),
            _ => None,
        }
    }
}

pub struct Project {
    pub mesh: Mesh2D,
    pub adofai_level_file: String, // path to level.adofai
    pub image_file: String,        // image.png (stored in the level's directory)
    pub path_to_project: String,   // <level_dir>/<image_stem>.cat
    pub animation: AnimationTimeline,
}

#[derive(Serialize, Deserialize)]
pub struct ProjectJsonDto {
    pub adofai_level_file: String,
    pub image_file: String,
    pub animation: AnimationTimelineJsonDto,
}
impl ProjectJsonDto {
    pub fn from_actual_project(project: &Project) -> Self {
        let mut tracks: Vec<TimelineTrackJsonDto> =
            Vec::with_capacity(project.animation.tracks.len());

        for track in &project.animation.tracks {
            tracks.push(TimelineTrackJsonDto {
                pin_id: track.pin_id,
                keyframes: track.keyframes.clone(),
            });
        }

        ProjectJsonDto {
            adofai_level_file: project.adofai_level_file.clone(),
            image_file: project.image_file.clone(),
            animation: AnimationTimelineJsonDto {
                total_frames: project.animation.total_frames,
                fps: project.animation.fps,
                tracks: tracks,
            },
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct AnimationTimelineJsonDto {
    pub total_frames: u32,
    pub fps: u32,
    pub tracks: Vec<TimelineTrackJsonDto>,
}
#[derive(Serialize, Deserialize)]
pub struct TimelineTrackJsonDto {
    pub pin_id: u32,
    pub keyframes: Vec<KeyFrame>,
}

impl Project {
    /// Creates a new project using an ADOFAI level and an image.
    /// Both arguments must be full paths to their files.
    /// If the level directory doesn't contain the chosen image, copies it there.
    pub fn new(path_to_adofai_level: String, path_to_image: String) -> Result<Self, ProjectError> {
        let level_path = Path::new(&path_to_adofai_level);
        let image_path = Path::new(&path_to_image);

        let directory: PathBuf = match level_path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
            Some(_) => PathBuf::from("."),
            None => {
                return Err(ProjectError::MissingParentDirectory(
                    level_path.to_path_buf(),
                ));
            }
        };

        let image_file_os = image_path
            .file_name()
            .ok_or_else(|| ProjectError::MissingFileName(image_path.to_path_buf()))?;
        let image_file = image_file_os
            .to_str()
            .ok_or_else(|| ProjectError::InvalidUtf8Path(image_path.to_path_buf()))?
            .to_owned();

        let image_stem_os = image_path
            .file_stem()
            .ok_or_else(|| ProjectError::MissingFileStem(image_path.to_path_buf()))?;
        let image_stem = image_stem_os
            .to_str()
            .ok_or_else(|| ProjectError::InvalidUtf8Path(image_path.to_path_buf()))?;

        let dest_image = directory.join(&image_file);
        if !dest_image.exists() {
            if !image_path.exists() {
                return Err(ProjectError::SourceImageNotFound(image_path.to_path_buf()));
            }
            fs::copy(image_path, &dest_image).map_err(|source| ProjectError::CopyImageFailed {
                from: image_path.to_path_buf(),
                to: dest_image.clone(),
                source,
            })?;
        }

        let path_to_project = directory
            .join(format!("{image_stem}.cat"))
            .to_string_lossy()
            .into_owned();

        let buffer = fs::read(&dest_image).map_err(|source| ProjectError::ReadImageFailed {
            path: dest_image.clone(),
            source,
        })?;

        let image =
            image::load_from_memory(&buffer).map_err(|source| ProjectError::DecodeImageFailed {
                path: dest_image,
                source,
            })?;

        let mesh = Mesh2D::from_size(
            image.width(),
            image.height(),
            MESH2D_DEFAULT_GRID,
            MESH2D_DEFAULT_GRID,
        );

        Ok(Self {
            mesh,
            adofai_level_file: path_to_adofai_level,
            image_file,
            path_to_project,
            animation: AnimationTimeline {
                total_frames: 120,
                fps: 5,
                tracks: vec![],
            },
        })
    }
    pub fn save(&self) {
        let dto = ProjectJsonDto::from_actual_project(self);
    }
}
