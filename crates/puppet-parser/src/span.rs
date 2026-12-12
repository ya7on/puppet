/// Identifies the source whose UTF-8 byte offsets a span describes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceId(pub usize);

pub type Span = chumsky::span::SimpleSpan<usize, SourceId>;
pub type Spanned<T> = chumsky::span::Spanned<T, Span>;
