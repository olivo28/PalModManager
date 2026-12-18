use std::fs::File;
use std::io::Read;
use std::path::Path;
use tauri::State;
use zip::ZipArchive;

use crate::commands::config_commands::get_full_mod_file_path;
use crate::state::AppState;

/// Extracts readable Markdown from a .docx archive (`word/document.xml`).
pub fn extract_docx_to_markdown(path: &Path) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("Failed to open .docx file: {}", e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Invalid .docx archive: {}", e))?;

    let mut xml_entry = archive
        .by_name("word/document.xml")
        .map_err(|e| format!("Missing word/document.xml in .docx: {}", e))?;

    let mut xml = String::new();
    xml_entry
        .read_to_string(&mut xml)
        .map_err(|e| format!("Failed to read word/document.xml: {}", e))?;

    let md = parse_wordprocessing_ml(&xml);
    crate::logger::log(&format!(
        "[Editor] Extracted .docx preview from '{}' ({} chars)",
        path.display(),
        md.len()
    ));
    Ok(md)
}

#[tauri::command]
pub fn open_mod_file_external(
    mod_id: String,
    file_path: String,
    state: State<AppState>,
) -> Result<(), String> {
    let full_path = {
        let data = state.data.lock().map_err(|e| e.to_string())?;
        let mod_info = data.mods.iter().find(|m| m.id == mod_id).ok_or("Mod not found")?;
        get_full_mod_file_path(mod_info, &file_path)?
    };
    if !full_path.exists() {
        return Err(format!("File does not exist: {}", full_path.display()));
    }
    crate::logger::log(&format!("[Editor] Opening external file: {}", full_path.display()));
    crate::system_open::open_path_in_system(&full_path)
}

fn parse_wordprocessing_ml(xml: &str) -> String {
    let body = extract_body_slice(xml);
    let mut out = Vec::new();
    let mut cursor = 0usize;

    while cursor < body.len() {
        let rest = &body[cursor..];
        let next_p = find_tag_start(rest, "<w:p");
        let next_tbl = find_tag_start(rest, "<w:tbl");

        match (next_p, next_tbl) {
            (Some(p_idx), Some(t_idx)) if t_idx < p_idx => {
                if let Some((block, consumed)) = extract_balanced_block(&rest[t_idx..], "<w:tbl", "</w:tbl>") {
                    let table_md = parse_table_block(block);
                    if !table_md.is_empty() {
                        out.push(table_md);
                    }
                    cursor += t_idx + consumed;
                } else {
                    break;
                }
            }
            (Some(p_idx), _) => {
                if let Some((block, consumed)) = extract_balanced_block(&rest[p_idx..], "<w:p", "</w:p>") {
                    let para_md = parse_paragraph_block(block);
                    if !para_md.is_empty() {
                        out.push(para_md);
                    }
                    cursor += p_idx + consumed;
                } else {
                    break;
                }
            }
            (None, Some(t_idx)) => {
                if let Some((block, consumed)) = extract_balanced_block(&rest[t_idx..], "<w:tbl", "</w:tbl>") {
                    let table_md = parse_table_block(block);
                    if !table_md.is_empty() {
                        out.push(table_md);
                    }
                    cursor += t_idx + consumed;
                } else {
                    break;
                }
            }
            (None, None) => break,
        }
    }

    out.join("\n\n")
}

fn extract_body_slice(xml: &str) -> &str {
    if let Some(start) = xml.find("<w:body") {
        if let Some(open_end) = xml[start..].find('>') {
            let content_start = start + open_end + 1;
            if let Some(end) = xml[content_start..].rfind("</w:body>") {
                return &xml[content_start..content_start + end];
            }
        }
    }
    xml
}

fn find_tag_start(haystack: &str, tag_prefix: &str) -> Option<usize> {
    let mut offset = 0usize;
    while let Some(idx) = haystack[offset..].find(tag_prefix) {
        let abs = offset + idx;
        let after = haystack.as_bytes().get(abs + tag_prefix.len()).copied();
        if matches!(after, Some(b'>') | Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n') | Some(b'/')) {
            return Some(abs);
        }
        offset = abs + tag_prefix.len();
    }
    None
}

fn extract_balanced_block<'a>(slice: &'a str, open_prefix: &str, close_tag: &str) -> Option<(&'a str, usize)> {
    let open_end = slice.find('>')?;
    if slice[..open_end].ends_with('/') {
        return Some((&slice[..open_end + 1], open_end + 1));
    }
    let mut depth = 1usize;
    let mut pos = open_end + 1;
    while pos < slice.len() {
        let next_open = find_tag_start(&slice[pos..], open_prefix);
        let next_close = slice[pos..].find(close_tag);
        match (next_open, next_close) {
            (Some(o), Some(c)) if o < c => {
                if let Some(tag_end) = slice[pos + o..].find('>') {
                    if !slice[pos + o..pos + o + tag_end].ends_with('/') {
                        depth += 1;
                    }
                    pos += o + tag_end + 1;
                } else {
                    return None;
                }
            }
            (_, Some(c)) => {
                depth -= 1;
                let end = pos + c + close_tag.len();
                if depth == 0 {
                    return Some((&slice[..end], end));
                }
                pos = end;
            }
            _ => return None,
        }
    }
    None
}

fn parse_paragraph_block(block: &str) -> String {
    let text = extract_paragraph_text(block).trim().to_string();
    if text.is_empty() {
        return String::new();
    }

    if let Some(style) = extract_attr_value(block, "<w:pStyle", "w:val") {
        let lower = style.to_lowercase();
        if lower == "title" {
            return format!("# {}", text);
        }
        if lower == "subtitle" {
            return format!("## {}", text);
        }
        if let Some(num_str) = lower.strip_prefix("heading") {
            if let Ok(level) = num_str.trim().parse::<usize>() {
                let hashes = "#".repeat(level.clamp(1, 6));
                return format!("{} {}", hashes, text);
            }
        }
    }

    if block.contains("<w:numPr>") || block.contains("<w:numPr ") {
        return format!("- {}", text);
    }

    text
}

fn parse_table_block(table_block: &str) -> String {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut pos = 0usize;

    while let Some(tr_idx) = find_tag_start(&table_block[pos..], "<w:tr") {
        let start = pos + tr_idx;
        let Some((row_block, consumed)) = extract_balanced_block(&table_block[start..], "<w:tr", "</w:tr>") else {
            break;
        };
        let mut cells = Vec::new();
        let mut cpos = 0usize;
        while let Some(tc_idx) = find_tag_start(&row_block[cpos..], "<w:tc") {
            let cstart = cpos + tc_idx;
            let Some((cell_block, cconsumed)) = extract_balanced_block(&row_block[cstart..], "<w:tc", "</w:tc>") else {
                break;
            };
            let cell_text = extract_cell_text(cell_block).replace('|', "\\|").replace('\n', " ");
            cells.push(cell_text.trim().to_string());
            cpos = cstart + cconsumed;
        }
        if !cells.is_empty() {
            rows.push(cells);
        }
        pos = start + consumed;
    }

    if rows.is_empty() {
        return String::new();
    }

    let col_count = rows.iter().map(|r| r.len()).max().unwrap_or(1);
    let mut md_rows = Vec::with_capacity(rows.len() + 1);
    for (idx, row) in rows.iter().enumerate() {
        let mut padded = row.clone();
        padded.resize(col_count, String::new());
        md_rows.push(format!("| {} |", padded.join(" | ")));
        if idx == 0 {
            let sep = vec!["---"; col_count].join(" | ");
            md_rows.push(format!("| {} |", sep));
        }
    }
    md_rows.join("\n")
}

fn extract_cell_text(cell_block: &str) -> String {
    let mut parts = Vec::new();
    let mut pos = 0usize;
    while let Some(p_idx) = find_tag_start(&cell_block[pos..], "<w:p") {
        let start = pos + p_idx;
        let Some((p_block, consumed)) = extract_balanced_block(&cell_block[start..], "<w:p", "</w:p>") else {
            break;
        };
        let t = extract_paragraph_text(p_block).trim().to_string();
        if !t.is_empty() {
            parts.push(t);
        }
        pos = start + consumed;
    }
    parts.join(" ")
}

fn extract_paragraph_text(block: &str) -> String {
    let mut out = String::new();
    let mut pos = 0usize;
    while pos < block.len() {
        let rest = &block[pos..];
        let Some(lt) = rest.find('<') else {
            break;
        };
        let tag_start = pos + lt;
        let Some(gt) = block[tag_start..].find('>') else {
            break;
        };
        let tag = &block[tag_start..tag_start + gt + 1];
        if tag.starts_with("<w:t") && !tag.ends_with("/>") {
            let text_start = tag_start + gt + 1;
            if let Some(close_rel) = block[text_start..].find("</w:t>") {
                let raw_text = &block[text_start..text_start + close_rel];
                out.push_str(&decode_xml_entities(raw_text));
                pos = text_start + close_rel + "</w:t>".len();
                continue;
            }
        } else if tag.starts_with("<w:tab") {
            out.push_str("    ");
        } else if tag.starts_with("<w:br") || tag.starts_with("<w:cr") {
            out.push('\n');
        }
        pos = tag_start + gt + 1;
    }
    out
}

fn extract_attr_value(block: &str, tag_prefix: &str, attr_name: &str) -> Option<String> {
    let tag_idx = find_tag_start(block, tag_prefix)?;
    let tag_end = block[tag_idx..].find('>')?;
    let tag = &block[tag_idx..tag_idx + tag_end + 1];
    let needle = format!("{}=\"", attr_name);
    let attr_start = tag.find(&needle)? + needle.len();
    let attr_end = tag[attr_start..].find('"')?;
    Some(tag[attr_start..attr_start + attr_end].to_string())
}

fn decode_xml_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut pos = 0usize;
    while let Some(amp) = input[pos..].find('&') {
        out.push_str(&input[pos..pos + amp]);
        let after = &input[pos + amp..];
        if let Some(semi) = after.find(';') {
            let entity = &after[1..semi];
            let decoded = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16).ok().and_then(char::from_u32)
                }
                _ if entity.starts_with('#') => entity[1..].parse::<u32>().ok().and_then(char::from_u32),
                _ => None,
            };
            if let Some(ch) = decoded {
                out.push(ch);
                pos += amp + semi + 1;
                continue;
            }
        }
        out.push('&');
        pos += amp + 1;
    }
    out.push_str(&input[pos..]);
    out
}
