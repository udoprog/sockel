/// Declares a class-option struct: `#[non_exhaustive]`, so a field can be
/// added later without breaking anyone, with a chainable setter per field,
/// built as `InputBox::default().invalid(true)`.
#[cfg_attr(
    not(any(
        feature = "action-group",
        feature = "badge",
        feature = "chip",
        feature = "input",
        feature = "search-select"
    )),
    allow(unused_macros)
)]
macro_rules! class_options {
    (
        $(#[$meta:meta])*
        pub struct $name:ident {
            $(
                $(#[$field_meta:meta])*
                pub $field:ident: $ty:ty
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[non_exhaustive]
        pub struct $name {
            $(
                $(#[$field_meta])*
                pub $field: $ty,
            )*
        }

        impl $name {
            $(
                #[must_use]
                pub fn $field(mut self, $field: $ty) -> Self {
                    self.$field = $field;
                    self
                }
            )*
        }
    };
}
