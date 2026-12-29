use std::{
    fmt,
    fs::{self, File},
    io::{self, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

use serde::{Deserialize, Serialize};

use crate::model::{AnimationTimeline, ImageAsset, KeyFrame, Mesh2D, TimelineTrackData};

pub const MESH2D_DEFAULT_GRID: u32 = 16;

#[derive(Debug)]
pub enum OpenError {
    Io(io::Error),
    Deserialize(serde_json::Error),
    MissingParentDirectory(PathBuf),
    ReadImageFailed {
        path: PathBuf,
        source: io::Error,
    },
    DecodeImageFailed {
        path: PathBuf,
        source: image::ImageError,
    },
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "failed to open project file: {err}"),
            Self::Deserialize(err) => write!(f, "failed to parse project JSON: {err}"),
            Self::MissingParentDirectory(path) => {
                write!(
                    f,
                    "could not determine parent directory for {}",
                    path.display()
                )
            }
            Self::ReadImageFailed { path, source } => {
                write!(f, "failed to read image {}: {source}", path.display())
            }
            Self::DecodeImageFailed { path, source } => {
                write!(f, "failed to decode image {}: {source}", path.display())
            }
        }
    }
}

impl std::error::Error for OpenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Deserialize(err) => Some(err),
            Self::ReadImageFailed { source, .. } => Some(source),
            Self::DecodeImageFailed { source, .. } => Some(source),
            Self::MissingParentDirectory(_) => None,
        }
    }
}

impl From<io::Error> for OpenError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<serde_json::Error> for OpenError {
    fn from(err: serde_json::Error) -> Self {
        Self::Deserialize(err)
    }
}

#[derive(Debug)]
pub enum SaveError {
    Serialize(serde_json::Error),
    Io(io::Error),
}

impl From<serde_json::Error> for SaveError {
    fn from(err: serde_json::Error) -> Self {
        Self::Serialize(err)
    }
}

impl From<io::Error> for SaveError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Serialize(err) => write!(f, "failed to serialize project JSON: {err}"),
            Self::Io(err) => write!(f, "failed to write project file: {err}"),
        }
    }
}

impl std::error::Error for SaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Serialize(err) => Some(err),
            Self::Io(err) => Some(err),
        }
    }
}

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
    pub adofai_level_file: String, // level.adofai (stored in the project's directory)
    pub image_file: String,        // image.png (stored in the project's directory)
    pub path_to_project: String,   // <level_dir>/<image_stem>.cat
    pub animation: AnimationTimeline,
    pub image: ImageAsset,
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

        let level_file_os = level_path
            .file_name()
            .ok_or_else(|| ProjectError::MissingFileName(level_path.to_path_buf()))?;
        let adofai_level_file = level_file_os
            .to_str()
            .ok_or_else(|| ProjectError::InvalidUtf8Path(level_path.to_path_buf()))?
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
            fs::copy(&image_path, &dest_image).map_err(|source| ProjectError::CopyImageFailed {
                from: image_path.to_path_buf(),
                to: dest_image.clone(),
                source,
            })?;
        }

        let path_to_project = directory
            .join(format!("{image_stem}.catd"))
            .to_string_lossy()
            .into_owned();

        let buffer = fs::read(&dest_image).map_err(|source| ProjectError::ReadImageFailed {
            path: dest_image.clone(),
            source,
        })?;

        let image =
            image::load_from_memory(&buffer).map_err(|source| ProjectError::DecodeImageFailed {
                path: dest_image.clone(),
                source,
            })?;

        let mesh = Mesh2D::from_size(
            image.width(),
            image.height(),
            MESH2D_DEFAULT_GRID,
            MESH2D_DEFAULT_GRID,
        );

        let rgba = image.into_rgba8();
        let (width, height) = &rgba.dimensions();

        Ok(Self {
            mesh,
            adofai_level_file: adofai_level_file,
            image_file,
            path_to_project,
            animation: AnimationTimeline {
                total_frames: 120,
                fps: 5,
                tracks: vec![],
            },
            image: ImageAsset {
                path: dest_image,
                width: *width,
                height: *height,
                rgba: Arc::from(rgba.into_raw()),
            },
        })
    }
    /// Saves the current project.
    pub fn save(&self) -> Result<(), SaveError> {
        let dto = ProjectJsonDto::from_actual_project(self);
        let json = serde_json::to_string_pretty(&dto)?;

        let path = Path::new(&self.path_to_project);
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);

        writer.write_all(json.as_bytes())?;
        writer.flush()?;
        Ok(())
    }

    /// Reads a file, takes bytes from it and then deserializes it as an actual project.
    pub fn open(path: String) -> Result<Project, OpenError> {
        let project_path = Path::new(&path);
        let directory = project_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));

        let file = File::open(project_path)?;
        let reader = BufReader::new(file);
        let dto: ProjectJsonDto = serde_json::from_reader(reader)?;

        let image_path = directory.join(&dto.image_file);
        let buffer = fs::read(&image_path).map_err(|source| OpenError::ReadImageFailed {
            path: image_path.clone(),
            source,
        })?;
        let image =
            image::load_from_memory(&buffer).map_err(|source| OpenError::DecodeImageFailed {
                path: image_path.clone(),
                source,
            })?;

        let mesh = Mesh2D::from_size(
            image.width(),
            image.height(),
            MESH2D_DEFAULT_GRID,
            MESH2D_DEFAULT_GRID,
        );

        let tracks: Vec<TimelineTrackData> = dto
            .animation
            .tracks
            .into_iter()
            .map(|t| {
                let mut keyframes = t.keyframes;
                keyframes.sort_by_key(|k| k.frame);
                let pin_id = t.pin_id;
                TimelineTrackData {
                    pin_id,
                    label: Some(format!("Pin Point {pin_id}")),
                    keyframes,
                }
            })
            .collect();

        let rgba = image.into_rgba8();
        let (width, height) = &rgba.dimensions();

        Ok(Self {
            mesh,
            adofai_level_file: dto.adofai_level_file,
            image_file: dto.image_file,
            path_to_project: path,
            animation: AnimationTimeline {
                total_frames: dto.animation.total_frames,
                fps: dto.animation.fps,
                tracks,
            },
            image: ImageAsset {
                path: image_path,
                width: *width,
                height: *height,
                rgba: Arc::from(rgba.into_raw()),
            },
        })
    }
}
