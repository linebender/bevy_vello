use thiserror::{self, Error};

/// Errors that can occur while reading or parsing a vector asset.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum VectorLoaderError {
    /// Reading the asset data failed.
    #[error("Could not load file: {0}")]
    Io(#[from] std::io::Error),
    /// The asset data could not be decoded as UTF-8.
    #[error("Could not parse utf-8: {0}")]
    FromStrUtf8(#[from] std::str::Utf8Error),
    /// Parsing the SVG document failed.
    #[cfg(feature = "svg")]
    #[error("Could not parse svg: {0}")]
    VelloSvg(#[from] vello_svg::Error),
    /// Parsing the Lottie composition failed.
    #[cfg(feature = "lottie")]
    #[error("Could not parse lottie: {0}")]
    Velato(#[from] velato::Error),
}
