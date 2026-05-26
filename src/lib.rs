wit_bindgen::generate!({
    path: "wit",
    world: "component",
});

struct Component;

impl exports::wasco_dev::ironpress::pdf::Guest for Component {
    fn html_to_pdf(html: String) -> Result<Vec<u8>, ConversionError> {
        convert_html_to_pdf(&html)
    }
}

export!(Component);

use exports::wasco_dev::ironpress::pdf::{ConversionError, ErrorCodes};

fn convert_html_to_pdf(html: &str) -> Result<Vec<u8>, ConversionError> {
    ironpress::html_to_pdf(html).map_err(|error| ConversionError {
        code: error_code(&error),
        message: error.to_string(),
    })
}

fn error_code(error: &ironpress::IronpressError) -> ErrorCodes {
    match error {
        ironpress::IronpressError::ParseError(_) => ErrorCodes::ParseError,
        ironpress::IronpressError::CssError(_) => ErrorCodes::CssError,
        ironpress::IronpressError::LayoutError(_) => ErrorCodes::LayoutError,
        ironpress::IronpressError::RenderError(_) => ErrorCodes::RenderError,
        ironpress::IronpressError::FontError(_) => ErrorCodes::FontError,
        ironpress::IronpressError::IoError(_) => ErrorCodes::IoError,
        ironpress::IronpressError::SecurityError(_) => ErrorCodes::SecurityError,
    }
}
