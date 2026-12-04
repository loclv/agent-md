use crate::format::frontmatter;

#[derive(Debug, PartialEq, Clone)]
pub enum MarkdownBlock {
	Frontmatter(String),
	Heading {
		level: u32,
		text: String,
		raw: String,
		line: usize,
	},
	CodeBlock {
		language: Option<String>,
		content: String,
		raw: String,
	},
	Table {
		header: String,
		separator: String,
		rows: Vec<String>,
		raw: String,
	},
	List {
		items: Vec<String>,
		raw: String,
	},
	Html(String),
	MathBlock(String),
	Paragraph(String),
	BlankLine,
	HorizontalRule(String),
}

pub struct ParsedMarkdown {
	pub blocks: Vec<MarkdownBlock>,
}

pub fn parse(content: &str) -> ParsedMarkdown {
	if let Some(start_line) = crate::rules::find_unclosed_code_block(content) {
		panic!(
			"Syntax Error: Code block starting at line {} is missing a closing fence",
			start_line
		);
	}

	let lines: Vec<&str> = content.lines().collect();
	let mut blocks = Vec::new();
	let mut i = 0;

	// Handle Frontmatter
	if frontmatter::is_frontmatter_start(&lines) {
		let mut fm_content = String::new();
		fm_content.push_str(lines[0]);
		fm_content.push('\n');
		i += 1;
		while i < lines.len() {
			let line = lines[i];
			fm_content.push_str(line);
			fm_content.push('\n');
			if frontmatter::is_frontmatter_end(line.trim(), i) {
				i += 1;
				break;
			}
			i += 1;
		}
		blocks.push(MarkdownBlock::Frontmatter(fm_content));
	}

	let mut in_code_block = false;
	let mut code_block_raw = String::new();
	let mut code_block_lang = None;
	let mut code_block_content = String::new();
	let mut code_fence_char = '`';
	let mut code_fence_len = 0;

	while i < lines.len() {
		let line = lines[i];
		let trimmed = line.trim();

		// Code Block handling
		if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
			let fence_char = trimmed.as_bytes()[0] as char;
			let fence_len = trimmed.chars().take_while(|&c| c == fence_char).count();
			if !in_code_block {
				in_code_block = true;
				code_fence_char = fence_char;
				code_fence_len = fence_len;
				code_block_lang = Some(trimmed[fence_len..].trim().to_string());
				code_block_raw = line.to_string();
				code_block_raw.push('\n');
				code_block_content = String::new();
			} else if fence_char == code_fence_char
				&& fence_len >= code_fence_len
				&& trimmed[fence_len..].trim().is_empty()
			{
				in_code_block = false;
				code_block_raw.push_str(line);
				code_block_raw.push('\n');
				blocks.push(MarkdownBlock::CodeBlock {
					language: if code_block_lang.as_deref() == Some("") {
						None
					} else {
						code_block_lang.clone()
					},
					content: code_block_content.clone(),
					raw: code_block_raw.clone(),
				});
			} else {
				code_block_content.push_str(line);
				code_block_content.push('\n');
				code_block_raw.push_str(line);
				code_block_raw.push('\n');
			}
			i += 1;
			continue;
		}

		if in_code_block {
			code_block_content.push_str(line);
			code_block_content.push('\n');
			code_block_raw.push_str(line);
			code_block_raw.push('\n');
			i += 1;
			continue;
		}

		// Display Math Block handling ($$)
		if let Some(rest) = trimmed.strip_prefix("$$") {
			if !rest.starts_with('$') {
				// Single-line display math block: $$...$$
				if rest.contains("$$") {
					let mut math_raw = line.to_string();
					math_raw.push('\n');
					blocks.push(MarkdownBlock::MathBlock(math_raw));
					i += 1;
					continue;
				}

				// Multi-line display math block
				let mut math_raw = String::new();
				math_raw.push_str(line);
				math_raw.push('\n');
				i += 1;
				while i < lines.len() {
					let current_line = lines[i];
					let current_trimmed = current_line.trim();
					math_raw.push_str(current_line);
					math_raw.push('\n');
					if current_trimmed.ends_with("$$") {
						i += 1;
						break;
					}
					i += 1;
				}
				blocks.push(MarkdownBlock::MathBlock(math_raw));
				continue;
			}
		}

		// Blank line
		if trimmed.is_empty() {
			blocks.push(MarkdownBlock::BlankLine);
			i += 1;
			continue;
		}

		// ATX Heading
		if trimmed.starts_with('#') {
			let hash_count = trimmed.chars().take_while(|&c| c == '#').count();
			if (1..=6).contains(&hash_count) {
				let rest = &trimmed[hash_count..];
				if rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t') {
					let mut heading_text = rest.trim();
					if heading_text.ends_with('#') {
						let stripped = heading_text.trim_end_matches('#');
						if stripped.is_empty() || stripped.ends_with([' ', '\t']) {
							heading_text = stripped.trim_end();
						}
					}
					blocks.push(MarkdownBlock::Heading {
						level: hash_count as u32,
						text: heading_text.to_string(),
						raw: line.to_string(),
						line: i + 1,
					});
					i += 1;
					continue;
				}
			}
		}

		// Horizontal Rule
		if crate::format::is_horizontal_rule(trimmed) {
			blocks.push(MarkdownBlock::HorizontalRule(line.to_string()));
			i += 1;
			continue;
		}

		// List Item
		if crate::rules::detect_list_item(trimmed).is_some()
			|| crate::rules::is_empty_list_item(line)
		{
			let mut list_raw = String::new();
			let mut items = Vec::new();
			let mut list_in_code_block = false;
			while i < lines.len() {
				let current_line = lines[i];
				let current_trimmed = current_line.trim();

				let is_fence =
					current_trimmed.starts_with("```") || current_trimmed.starts_with("~~~");
				if is_fence {
					if !list_in_code_block {
						if current_line.starts_with(' ') || current_line.starts_with('\t') {
							list_in_code_block = true;
						}
					} else {
						list_in_code_block = false;
					}
				}

				if current_trimmed.is_empty() && !list_in_code_block {
					break; // Blank line ends the list (for now, simple)
				}
				// Check if it's a list item or indented content
				if crate::rules::detect_list_item(current_trimmed).is_some()
					|| crate::rules::is_empty_list_item(current_line)
					|| current_line.starts_with(' ')
					|| current_line.starts_with('\t')
					|| list_in_code_block
				{
					list_raw.push_str(current_line);
					list_raw.push('\n');
					items.push(current_line.to_string());
					i += 1;
				} else {
					break;
				}
			}
			blocks.push(MarkdownBlock::List {
				items,
				raw: list_raw,
			});
			continue;
		}

		// Table (simple detection: line contains |)
		if trimmed.starts_with('|')
			|| (trimmed.contains('|')
				&& i + 1 < lines.len()
				&& lines[i + 1].trim().contains('|')
				&& lines[i + 1].trim().contains('-'))
		{
			// This is a bit simplified, but let's try to group table lines
			let mut table_raw = String::new();
			while i < lines.len() && lines[i].trim().contains('|') {
				table_raw.push_str(lines[i]);
				table_raw.push('\n');
				i += 1;
			}
			// For now, just store table as raw, but we could structure it more
			blocks.push(MarkdownBlock::Table {
				header: String::new(),    // Placeholder
				separator: String::new(), // Placeholder
				rows: Vec::new(),         // Placeholder
				raw: table_raw,
			});
			continue;
		}

		// HTML Block handling
		if crate::format::html::is_html_block_start(trimmed) {
			let mut html_raw = String::new();
			let mut tag_stack: Vec<String> = Vec::new();
			let mut in_comment = false;
			let mut has_opened = false;

			while i < lines.len() {
				let current_line = lines[i];
				let current_trimmed = current_line.trim();

				if current_trimmed.is_empty() {
					break;
				}
				if current_trimmed.starts_with("```") || current_trimmed.starts_with('#') {
					break;
				}
				if has_opened
					&& tag_stack.is_empty()
					&& !in_comment
					&& !crate::format::html::is_html_block_start(current_trimmed)
				{
					break;
				}

				html_raw.push_str(current_line);
				html_raw.push('\n');

				crate::format::html::update_tag_state(
					current_line,
					&mut tag_stack,
					&mut in_comment,
				);
				if !tag_stack.is_empty() || in_comment {
					has_opened = true;
				}

				i += 1;

				if has_opened && tag_stack.is_empty() && !in_comment && i < lines.len() {
					let next_trimmed = lines[i].trim();
					if next_trimmed.is_empty()
						|| !crate::format::html::is_html_block_start(next_trimmed)
					{
						break;
					}
				}
			}

			blocks.push(MarkdownBlock::Html(html_raw));
			continue;
		}

		// Paragraph (default)
		blocks.push(MarkdownBlock::Paragraph(line.to_string()));
		i += 1;
	}

	ParsedMarkdown { blocks }
}

#[cfg(test)]
mod heading_closing_tests {
	use super::*;

	#[test]
	fn trailing_hashes_require_whitespace_to_close_heading() {
		for (input, expected) in [
			("# C#", "C#"),
			("# title###", "title###"),
			("# title ###", "title"),
			("# title\t##", "title"),
			("# ###", ""),
		] {
			let parsed = parse(input);
			assert!(
				matches!(&parsed.blocks[0], MarkdownBlock::Heading { text, .. } if text == expected),
				"{input:?}"
			);
		}
	}
}

#[cfg(test)]
mod fence_regression_tests {
	use super::*;

	#[test]
	fn frontmatter_fence_is_not_a_markdown_code_block() {
		let parsed = parse("---\nexample: |\n  ```\n---\n# Title\n");
		assert!(matches!(&parsed.blocks[0], MarkdownBlock::Frontmatter(_)));
		assert!(
			matches!(&parsed.blocks[1], MarkdownBlock::Heading { text, line: 5, .. } if text == "Title")
		);
	}

	#[test]
	fn fence_with_trailing_text_inside_code_is_preserved() {
		for marker in ["```", "~~~"] {
			let input = format!("{marker}text\n{marker}example\n# code\n{marker}\n# after");
			let parsed = parse(&input);
			assert!(
				matches!(&parsed.blocks[0], MarkdownBlock::CodeBlock { content, .. } if content == &format!("{marker}example\n# code\n"))
			);
			assert!(
				matches!(&parsed.blocks[1], MarkdownBlock::Heading { text, .. } if text == "after")
			);
		}
	}

	#[test]
	fn preserves_shorter_and_different_fences_inside_blocks() {
		for (input, language, content) in [
			(
				"````rust\n```\n# code\n~~~\n````\n# after",
				"rust",
				"```\n# code\n~~~\n",
			),
			(
				"~~~python\n```\n# code\n~~~~\n# after",
				"python",
				"```\n# code\n",
			),
		] {
			let parsed = parse(input);
			assert!(
				matches!(&parsed.blocks[0], MarkdownBlock::CodeBlock { language: Some(lang), content: body, .. } if lang == language && body == content)
			);
			assert!(
				matches!(&parsed.blocks[1], MarkdownBlock::Heading { text, .. } if text == "after")
			);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_parse_frontmatter() {
		let content = "---\ntitle: Test\n---\n# Heading";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 2);
		match &parsed.blocks[0] {
			MarkdownBlock::Frontmatter(s) => assert_eq!(s, "---\ntitle: Test\n---\n"),
			_ => panic!("Expected Frontmatter block"),
		}
	}

	#[test]
	fn test_parse_code_block() {
		let content = "```rust\nfn main() {}\n```";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 1);
		match &parsed.blocks[0] {
			MarkdownBlock::CodeBlock {
				language, content, ..
			} => {
				assert_eq!(language.as_deref(), Some("rust"));
				assert_eq!(content, "fn main() {}\n");
			}
			_ => panic!("Expected CodeBlock"),
		}
	}

	#[test]
	fn test_parse_list() {
		let content = "Text\n- Item 1\n- Item 2";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 2);
		match &parsed.blocks[0] {
			MarkdownBlock::Paragraph(s) => assert_eq!(s, "Text"),
			_ => panic!("Expected Paragraph"),
		}
		match &parsed.blocks[1] {
			MarkdownBlock::List { items, .. } => assert_eq!(items.len(), 2),
			_ => panic!("Expected List"),
		}
	}

	#[test]
	fn test_parse_multiple_tables() {
		let content = "| T1 |\n|---|\n| V1 |\n\nText\n\n| T2 |\n|---|\n| V2 |\n";
		let parsed = parse(content);
		// Table, BlankLine, Paragraph, BlankLine, Table
		assert_eq!(parsed.blocks.len(), 5);
		assert!(matches!(parsed.blocks[0], MarkdownBlock::Table { .. }));
		assert!(matches!(parsed.blocks[1], MarkdownBlock::BlankLine));
		assert!(matches!(parsed.blocks[2], MarkdownBlock::Paragraph(_)));
		assert!(matches!(parsed.blocks[3], MarkdownBlock::BlankLine));
		assert!(matches!(parsed.blocks[4], MarkdownBlock::Table { .. }));
	}

	#[test]
	fn test_parse_indented_list() {
		let content = "- Item 1\n  - Subitem 1\n  - Subitem 2\n- Item 2";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 1);
		match &parsed.blocks[0] {
			MarkdownBlock::List { items, .. } => assert_eq!(items.len(), 4),
			_ => panic!("Expected List"),
		}
	}

	#[test]
	fn test_parse_empty_list_items() {
		let content = "- Item 1\n- \n- Item 2\n1. \n* ";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 1);
		match &parsed.blocks[0] {
			MarkdownBlock::List { items, .. } => assert_eq!(items.len(), 5),
			_ => panic!("Expected List"),
		}
	}

	#[test]
	fn test_parse_empty_list_item_solo() {
		let content = "- \n";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 1);
		match &parsed.blocks[0] {
			MarkdownBlock::List { items, .. } => assert_eq!(items.len(), 1),
			_ => panic!("Expected List"),
		}
	}

	#[test]
	fn test_parse_empty_list_item_tab_indented() {
		let content = "\t- \n\t- b\n";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 1);
		match &parsed.blocks[0] {
			MarkdownBlock::List { items, .. } => assert_eq!(items.len(), 2),
			_ => panic!("Expected List"),
		}
	}

	#[test]
	fn test_parse_empty_list_item_does_not_break_list() {
		let content = "- a\n- \n- b";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 1);
		match &parsed.blocks[0] {
			MarkdownBlock::List { items, .. } => assert_eq!(items.len(), 3),
			_ => panic!("Expected List"),
		}
	}

	#[test]
	fn test_parse_empty_list_item_blank_line_breaks_list() {
		let content = "- a\n- \n\n- b";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 3);
		assert!(matches!(parsed.blocks[0], MarkdownBlock::List { .. }));
		assert!(matches!(parsed.blocks[1], MarkdownBlock::BlankLine));
		assert!(matches!(parsed.blocks[2], MarkdownBlock::List { .. }));
	}

	#[test]
	fn test_parse_empty_list_item_within_code_block_in_list() {
		let content = "- item:\n  ```\n  - \n  - code\n  ```\n";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 1);
		match &parsed.blocks[0] {
			MarkdownBlock::List { items, .. } => assert_eq!(items.len(), 5),
			_ => panic!("Expected List"),
		}
	}

	#[test]
	fn test_parse_mixed_content() {
		let content =
			"# Title\n\nIntro.\n\n- L1\n- L2\n\n```js\nconst x = 1;\n```\n\n| H |\n|---|\n| V |\n";
		let parsed = parse(content);
		// Heading, BlankLine, Paragraph, BlankLine, List, BlankLine, CodeBlock, BlankLine, Table
		assert_eq!(parsed.blocks.len(), 9);
		assert!(matches!(parsed.blocks[0], MarkdownBlock::Heading { .. }));
		assert!(matches!(parsed.blocks[2], MarkdownBlock::Paragraph(_)));
		assert!(matches!(parsed.blocks[4], MarkdownBlock::List { .. }));
		assert!(matches!(parsed.blocks[6], MarkdownBlock::CodeBlock { .. }));
		assert!(matches!(parsed.blocks[8], MarkdownBlock::Table { .. }));
	}

	#[test]
	fn test_parse_display_math_single_line() {
		let content = "$$y = ax + b$$\n";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 1);
		match &parsed.blocks[0] {
			MarkdownBlock::MathBlock(raw) => assert_eq!(raw, "$$y = ax + b$$\n"),
			_ => panic!("Expected MathBlock"),
		}
	}

	#[test]
	fn test_parse_display_math_multiline() {
		let content = "$$\ny = ax + b\n$$\n";
		let parsed = parse(content);
		assert_eq!(parsed.blocks.len(), 1);
		match &parsed.blocks[0] {
			MarkdownBlock::MathBlock(raw) => assert_eq!(raw, "$$\ny = ax + b\n$$\n"),
			_ => panic!("Expected MathBlock"),
		}
	}
}
