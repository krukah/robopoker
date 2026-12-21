/// The TOML value shape a `.phh` key or element must have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TomlShape {
    String,
    Array,
    Numeric,
}

impl std::fmt::Display for TomlShape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::String => "string",
            Self::Array => "array",
            Self::Numeric => "numeric",
        })
    }
}
