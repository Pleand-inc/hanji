use super::Terminal;

impl Terminal {
    #[must_use]
    pub fn count_of_looks(&self) -> usize {
        self.looks.count_with_the_default()
    }

    #[must_use]
    pub fn count_of_links(&self) -> usize {
        self.links.count()
    }

    #[must_use]
    pub fn bytes_of_the_links(&self) -> usize {
        self.links.bytes()
    }

    #[must_use]
    pub fn bytes_of_the_string_that_is_read(&self) -> usize {
        self.reader.bytes_of_the_string()
    }
}
