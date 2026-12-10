#[derive(Default)]
pub struct Search {
    pub entering_text: bool,
    pub needle: String,
    pub onscreen: bool,
}
impl Search {
    pub fn is_empty(&self) -> bool {
        self.needle.is_empty()
    }
}
