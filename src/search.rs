#[derive(Default)]
pub struct Search {
    pub entering_text: bool,
    pub needle: String,
    pub onscreen: bool,
}
impl Search {
    /// Returns the search string if it is not empty
    pub fn needle(&self) -> Option<&str> {
        (!self.needle.is_empty()).then_some(&self.needle)
    }
}
