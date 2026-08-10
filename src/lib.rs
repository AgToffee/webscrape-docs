//! Documentation generator for scraper configurations.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocEntry { pub title: String, pub description: String, pub example: Option<String>, pub tags: Vec<String> }

pub struct DocGenerator { entries: Vec<DocEntry> }

impl DocGenerator {
    pub fn new() -> Self { Self { entries: Vec::new() } }

    pub fn add(&mut self, title: &str, desc: &str, example: Option<&str>, tags: Vec<&str>) {
        self.entries.push(DocEntry { title: title.into(), description: desc.into(), example: example.map(|s| s.into()), tags: tags.into_iter().map(String::from).collect() });
    }

    pub fn to_markdown(&self) -> String {
        let mut out = String::from("# Scraper Documentation\n\n");
        for entry in &self.entries {
            out.push_str(&format!("## {}\n\n{}\n\n", entry.title, entry.description));
            if let Some(ref ex) = entry.example { out.push_str(&format!("```rust\n{}\n```\n\n", ex)); }
            if !entry.tags.is_empty() { out.push_str(&format!("**Tags:** {}\n\n", entry.tags.join(", "))); }
        }
        out
    }

    pub fn to_json(&self) -> anyhow::Result<String> { Ok(serde_json::to_string_pretty(&self.entries)?) }

    pub fn generate_selector_reference(selectors: &HashMap<String, String>) -> String {
        let mut out = String::from("# CSS Selector Reference\n\n| Name | Selector |\n|------|----------|\n");
        let mut sorted: Vec<_> = selectors.iter().collect();
        sorted.sort_by_key(|(k, _)| k.as_str());
        for (name, sel) in sorted { out.push_str(&format!("| `{}` | `{}` |\n", name, sel)); }
        out
    }
}
