pub struct SimpleEditor {
    pub filename: String,
    pub lines: Vec<String>,
    pub cursor_y: usize,
    pub cursor_x: usize,
}

impl Default for SimpleEditor {
    fn default() -> Self {
        Self {
            filename: "scratch.rs".into(),
            lines: vec![
                "// Isolated scratchpad editor".into(),
                "fn main() {".into(),
                "    println!(\"Ready for local LLM code edits\");".into(),
                "}".into(),
            ],
            cursor_y: 3,
            cursor_x: 1,
        }
    }
}

impl SimpleEditor {
    pub fn insert_char(&mut self, c: char) {
        if let Some(line) = self.lines.get_mut(self.cursor_y) {
            line.insert(self.cursor_x.min(line.len()), c);
            self.cursor_x += c.len_utf8();
        }
    }

    pub fn backspace(&mut self) {
        if self.cursor_x > 0 {
            if let Some(line) = self.lines.get_mut(self.cursor_y) {
                let idx = self.cursor_x.saturating_sub(1).min(line.len());
                if idx < line.len() {
                    line.remove(idx);
                    self.cursor_x = idx;
                }
            }
        } else if self.cursor_y > 0 {
            let cur = self.lines.remove(self.cursor_y);
            self.cursor_y -= 1;
            self.cursor_x = self.lines[self.cursor_y].len();
            self.lines[self.cursor_y].push_str(&cur);
        }
    }

    pub fn newline(&mut self) {
        let rest = self.lines[self.cursor_y].split_off(self.cursor_x);
        self.cursor_y += 1;
        self.lines.insert(self.cursor_y, rest);
        self.cursor_x = 0;
    }
}
