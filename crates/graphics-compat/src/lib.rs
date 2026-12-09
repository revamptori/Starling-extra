//! Pure policy layer for deciding whether the planned GLES2/GL4ES renderer may start.
//!
//! This crate deliberately performs no GL calls. The platform backend must populate
//! `DeviceCaps` from a current EGL context and route every rendering feature according
//! to the returned policy. It is a safety gate, not proof of GL4ES integration.

use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeviceCaps {
    pub gl_version: String,
    pub vendor: String,
    pub renderer: String,
    pub extensions: Vec<String>,
    pub max_texture_size: u32,
    pub max_texture_units: u32,
    pub max_vertex_attributes: u32,
    pub max_renderbuffer_size: u32,
    pub gl4es_initialized: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Feature {
    PostProcessing,
    MultiColorAttachment,
    GpuReadback,
    NpotRepeat,
    Texture3d,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StartupError {
    Gl4esNotInitialized,
    InvalidVersion(String),
    RequiresGles2 { major: u8, minor: u8 },
    NoTextureUnits,
    InsufficientTextureSize { actual: u32, required: u32 },
    NoVertexAttributes,
    NoRenderbuffer,
}

impl fmt::Display for StartupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gl4esNotInitialized => write!(f, "GL4ES was not initialized after EGL context activation"),
            Self::InvalidVersion(v) => write!(f, "could not parse GLES version string: {v:?}"),
            Self::RequiresGles2 { major, minor } => write!(f, "GLES 2.0 required, device reports {major}.{minor}"),
            Self::NoTextureUnits => write!(f, "device reports no texture units"),
            Self::InsufficientTextureSize { actual, required } => write!(f, "maximum texture size {actual} is below required {required}"),
            Self::NoVertexAttributes => write!(f, "device reports no vertex attributes"),
            Self::NoRenderbuffer => write!(f, "device reports no renderbuffer capacity"),
        }
    }
}

impl std::error::Error for StartupError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderPolicy {
    pub max_texture_size: u32,
    pub max_texture_units: u32,
    pub max_vertex_attributes: u32,
    pub max_renderbuffer_size: u32,
    /// GL4ES is not treated as providing these capabilities by default.
    pub enabled_optional: Vec<Feature>,
}

/// Conservative requirements for the planned renderer, not measured Minecraft requirements.
/// Keep the minimum small and feature gates conservative until device tests establish more.
pub const REQUIRED_TEXTURE_SIZE: u32 = 256;

pub fn validate(caps: &DeviceCaps) -> Result<RenderPolicy, StartupError> {
    if !caps.gl4es_initialized {
        return Err(StartupError::Gl4esNotInitialized);
    }
    let (major, minor) = parse_gles_version(&caps.gl_version)
        .ok_or_else(|| StartupError::InvalidVersion(caps.gl_version.clone()))?;
    if major < 2 {
        return Err(StartupError::RequiresGles2 { major, minor });
    }
    if caps.max_texture_units == 0 {
        return Err(StartupError::NoTextureUnits);
    }
    if caps.max_texture_size < REQUIRED_TEXTURE_SIZE {
        return Err(StartupError::InsufficientTextureSize {
            actual: caps.max_texture_size,
            required: REQUIRED_TEXTURE_SIZE,
        });
    }
    if caps.max_vertex_attributes == 0 {
        return Err(StartupError::NoVertexAttributes);
    }
    if caps.max_renderbuffer_size == 0 {
        return Err(StartupError::NoRenderbuffer);
    }

    // Deliberately empty: optional rendering paths remain off until the real backend
    // runs explicit, validated probes for them on supported devices.
    Ok(RenderPolicy {
        max_texture_size: caps.max_texture_size,
        max_texture_units: caps.max_texture_units,
        max_vertex_attributes: caps.max_vertex_attributes,
        max_renderbuffer_size: caps.max_renderbuffer_size,
        enabled_optional: Vec::new(),
    })
}

/// Parse version strings such as `OpenGL ES 2.0 ...`, `OpenGL ES-CM 1.1`, or `2.0`.
/// Requires an exact numeric major.minor pair and does not accept malformed partial input.
pub fn parse_gles_version(version: &str) -> Option<(u8, u8)> {
    let bytes = version.as_bytes();
    for start in 0..bytes.len() {
        if !bytes[start].is_ascii_digit() {
            continue;
        }
        let major_start = start;
        let mut i = start;
        while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }
        if i >= bytes.len() || bytes[i] != b'.' { continue; }
        let major = version[major_start..i].parse::<u8>().ok()?;
        i += 1;
        let minor_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }
        if minor_start == i { continue; }
        let minor = version[minor_start..i].parse::<u8>().ok()?;
        return Some((major, minor));
    }
    None
}

/// Exact extension-token match; avoids false positives from substring checks.
pub fn has_extension(caps: &DeviceCaps, wanted: &str) -> bool {
    !wanted.is_empty() && caps.extensions.iter().any(|ext| ext == wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capable() -> DeviceCaps {
        DeviceCaps {
            gl_version: "OpenGL ES 2.0 V@145.0".into(),
            vendor: "test vendor".into(),
            renderer: "test renderer".into(),
            extensions: vec!["GL_OES_texture_npot".into()],
            max_texture_size: 4096,
            max_texture_units: 8,
            max_vertex_attributes: 8,
            max_renderbuffer_size: 4096,
            gl4es_initialized: true,
        }
    }

    #[test]
    fn parses_gles_strings() {
        assert_eq!(parse_gles_version("OpenGL ES 2.0 Vendor"), Some((2, 0)));
        assert_eq!(parse_gles_version("OpenGL ES-CM 1.1"), Some((1, 1)));
        assert_eq!(parse_gles_version("3.2"), Some((3, 2)));
        assert_eq!(parse_gles_version("unknown"), None);
    }

    #[test]
    fn refuses_uninitialized_or_legacy_context() {
        let mut c = capable();
        c.gl4es_initialized = false;
        assert_eq!(validate(&c), Err(StartupError::Gl4esNotInitialized));
        c.gl4es_initialized = true;
        c.gl_version = "OpenGL ES-CM 1.1".into();
        assert_eq!(validate(&c), Err(StartupError::RequiresGles2 { major: 1, minor: 1 }));
    }

    #[test]
    fn refuses_missing_mandatory_limits() {
        let mut c = capable();
        c.max_texture_units = 0;
        assert_eq!(validate(&c), Err(StartupError::NoTextureUnits));
        c.max_texture_units = 8;
        c.max_texture_size = 128;
        assert_eq!(validate(&c), Err(StartupError::InsufficientTextureSize { actual: 128, required: 256 }));
    }

    #[test]
    fn starts_conservatively_and_disables_optional_features() {
        let policy = validate(&capable()).unwrap();
        assert!(policy.enabled_optional.is_empty());
    }

    #[test]
    fn extension_match_uses_whole_tokens() {
        let c = capable();
        assert!(has_extension(&c, "GL_OES_texture_npot"));
        assert!(!has_extension(&c, "texture_npot"));
        assert!(!has_extension(&c, ""));
    }
}
