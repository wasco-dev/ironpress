mod bindings {
    wit_bindgen::generate!({ generate_all });

    use crate::Component;
    export!(Component);
}

struct Component;

impl bindings::exports::wasco_dev::ironpress::pdf::Guest for Component {
    fn html_to_pdf(html: String) -> Result<Vec<u8>, ConversionError> {
        convert_html_to_pdf(&html)
    }
}

use bindings::exports::wasco_dev::ironpress::pdf::ConversionError;

fn convert_html_to_pdf(html: &str) -> Result<Vec<u8>, ConversionError> {
    ironpress::html_to_pdf(html).map_err(error_code)
}

fn error_code(error: ironpress::IronpressError) -> ConversionError {
    use ironpress::IronpressError::*;

    match error {
        ParseError(error) => ConversionError::ParseError(error),
        CssError(error) => ConversionError::CssError(error),
        LayoutError(error) => ConversionError::LayoutError(error),
        RenderError(error) => ConversionError::RenderError(error),
        FontError(error) => ConversionError::FontError(error),
        IoError(error) => ConversionError::IoError(error.to_string()),
        SecurityError(error) => ConversionError::SecurityError(error),
    }
}
