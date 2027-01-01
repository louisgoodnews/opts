//! The device boundary of head tracking. A [`HeadPoseSource`] reports poses; this build opens the
//! no-op source, which never reports one. A TrackIR backend implements the same trait.

use super::pose::HeadPose;

/// A failure of a tracking device.
#[derive(Debug, thiserror::Error)]
pub enum HeadPoseError {
    /// The device stopped answering, or its library could not be read.
    #[error("head-tracking device failed: {0}")]
    Device(String),
}

/// A source of head poses.
pub trait HeadPoseSource: Send + Sync {
    /// A short name of the device, for the log.
    fn name(&self) -> &'static str;

    /// The newest pose, or `Ok(None)` when the device has no new frame.
    fn poll(&mut self) -> Result<Option<HeadPose>, HeadPoseError>;
}

/// The source of a build without a device backend: it never reports a pose.
#[derive(Debug, Default)]
pub struct NoopHeadPoseSource;

impl HeadPoseSource for NoopHeadPoseSource {
    fn name(&self) -> &'static str {
        "no device backend"
    }

    fn poll(&mut self) -> Result<Option<HeadPose>, HeadPoseError> {
        Ok(None)
    }
}

/// The source this build opens when head tracking is enabled (OPTS-045, M-0166, decision 0079):
/// binds the opentrack UDP receiver on `127.0.0.1:4242` and falls back to [`NoopHeadPoseSource`]
/// if the port cannot be bound.
#[must_use]
pub fn open_default_source() -> Box<dyn HeadPoseSource> {
    let addr =
        std::net::SocketAddr::from(([127, 0, 0, 1], super::opentrack::DEFAULT_OPENTRACK_PORT));
    match super::opentrack::OpentrackUdpSource::bind(addr) {
        Ok(source) => Box::new(source),
        Err(err) => {
            tracing::warn!(%addr, error = %err, "opentrack UDP bind failed; using no-op head-tracking source");
            Box::new(NoopHeadPoseSource)
        }
    }
}
