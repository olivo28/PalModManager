use super::types::*;
use regex::Regex;

/// Extracts the inner text of the first matching XML tag e.g. <Name>Text</Name>
fn extract_tag_text(xml: &str, tag: &str) -> Option<String> {
    let pattern = format!(r"(?is)<{}\b[^>]*>(.*?)</{}>", regex::escape(tag), regex::escape(tag));
    let text = Regex::new(&pattern).ok()?.captures(xml).map(|cap| cap[1].trim().to_string())?;
    let decoded = text
        .replace("&apos;", "'")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">");
    Some(decoded)
}

/// Extracts an attribute value from an XML tag string e.g. path="foo/bar" or name="Let's Crank It Up"
fn extract_attr(tag_str: &str, attr: &str) -> Option<String> {
    let pattern = format!(r#"(?i)\b{}\s*=\s*(?:"([^"]*)"|'([^']*)')"#, regex::escape(attr));
    let raw = Regex::new(&pattern).ok()?.captures(tag_str).and_then(|cap| {
        cap.get(1).or_else(|| cap.get(2)).map(|m| m.as_str().trim().to_string())
    })?;

    let decoded = raw
        .replace("&apos;", "'")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">");

    Some(decoded)
}

/// Extracts all matching tag blocks, returning (full_tag_with_attrs, inner_content)
fn extract_tag_blocks(xml: &str, tag: &str) -> Vec<(String, String)> {
    let pattern = format!(r"(?is)<({}\b[^>]*)>(.*?)</{}>", regex::escape(tag), regex::escape(tag));
    let Ok(re) = Regex::new(&pattern) else { return Vec::new(); };
    re.captures_iter(xml)
        .map(|cap| (cap[1].to_string(), cap[2].to_string()))
        .collect()
}

/// Extracts self-closing or paired tags for <file> and <folder>
fn parse_file_entries(xml: &str) -> Vec<FomodFileEntry> {
    let mut entries = Vec::new();
    let re_tags = Regex::new(r#"(?is)<(file|folder)\b([^>]*?)(?:/>|>)"#).unwrap();

    for cap in re_tags.captures_iter(xml) {
        let tag_type = cap[1].to_lowercase();
        let attrs = &cap[2];
        let is_folder = tag_type == "folder";

        let source = extract_attr(attrs, "source").unwrap_or_default();
        let destination = extract_attr(attrs, "destination").unwrap_or_default();
        let priority = extract_attr(attrs, "priority")
            .and_then(|p| p.parse::<i32>().ok())
            .unwrap_or(0);

        if !source.is_empty() {
            entries.push(FomodFileEntry {
                source,
                destination,
                priority,
                is_folder,
            });
        }
    }
    entries
}

/// Parses visibility / flagDependency conditions
fn parse_visibility(xml: &str) -> Option<FomodVisibility> {
    let vis_blocks = extract_tag_blocks(xml, "visible");
    let (vis_attrs, vis_content) = if let Some((attrs, content)) = vis_blocks.first() {
        (attrs.as_str(), content.as_str())
    } else {
        return None;
    };

    let operator = extract_attr(vis_attrs, "operator")
        .or_else(|| {
            let dep_blocks = extract_tag_blocks(vis_content, "dependencies");
            dep_blocks.first().and_then(|(d_attrs, _)| extract_attr(d_attrs, "operator"))
        })
        .unwrap_or_else(|| "And".to_string());
    let mut flag_deps = Vec::new();

    let re_dep = Regex::new(r#"(?is)<flagDependency\b([^>]*?)(?:/>|>(.*?)</flagDependency>)"#).unwrap();
    for cap in re_dep.captures_iter(vis_content) {
        let attrs = &cap[1];
        let flag = extract_attr(attrs, "flag").unwrap_or_default();
        let value = extract_attr(attrs, "value").unwrap_or_default();
        if !flag.is_empty() {
            flag_deps.push(FomodFlagDependency { flag, value });
        }
    }

    Some(FomodVisibility {
        operator,
        flag_dependencies: flag_deps,
    })
}

/// Parses info.xml metadata
pub fn parse_fomod_info(xml: &str) -> FomodInfo {
    let xml = xml.trim_start_matches('\u{feff}');
    FomodInfo {
        name: extract_tag_text(xml, "Name").unwrap_or_default(),
        author: extract_tag_text(xml, "Author").unwrap_or_default(),
        version: extract_tag_text(xml, "Version").unwrap_or_default(),
        description: extract_tag_text(xml, "Description").unwrap_or_default(),
        website: extract_tag_text(xml, "Website").unwrap_or_default(),
    }
}

/// Parses ModuleConfig.xml
pub fn parse_fomod_config(xml: &str) -> Result<FomodConfig, String> {
    let xml = xml.trim_start_matches('\u{feff}');
    let module_name = extract_tag_text(xml, "moduleName").unwrap_or_else(|| "Mod".to_string());

    let module_image = {
        let re_img = Regex::new(r#"(?is)<moduleImage\b([^>]*?)(?:/>|>(.*?)</moduleImage>)"#).unwrap();
        re_img.captures(xml).and_then(|cap| extract_attr(&cap[1], "path"))
    };

    // 1. Required Install Files
    let mut required_install_files = Vec::new();
    for (_attrs, content) in extract_tag_blocks(xml, "requiredInstallFiles") {
        required_install_files.extend(parse_file_entries(&content));
    }

    // 2. Install Steps
    let mut install_steps = Vec::new();
    let re_steps = Regex::new(r#"(?is)<installStep\b([^>]*)>(.*?)</installStep>"#).unwrap();

    let mut plugin_counter = 0;

    for cap_step in re_steps.captures_iter(xml) {
        let step_attrs = &cap_step[1];
        let step_content = &cap_step[2];

        let step_name = extract_attr(step_attrs, "name").unwrap_or_else(|| format!("Step {}", install_steps.len() + 1));
        let visible = parse_visibility(step_content);

        let mut groups = Vec::new();
        let re_groups = Regex::new(r#"(?is)<group\b([^>]*)>(.*?)</group>"#).unwrap();

        for cap_group in re_groups.captures_iter(step_content) {
            let group_attrs = &cap_group[1];
            let group_content = &cap_group[2];

            let group_name = extract_attr(group_attrs, "name").unwrap_or_else(|| "Options".to_string());
            let group_type = extract_attr(group_attrs, "type").unwrap_or_else(|| "SelectAny".to_string());

            let mut plugins = Vec::new();
            let re_plugins = Regex::new(r#"(?is)<plugin\b([^>]*)>(.*?)</plugin>"#).unwrap();

            for cap_plug in re_plugins.captures_iter(group_content) {
                let plug_attrs = &cap_plug[1];
                let plug_content = &cap_plug[2];

                plugin_counter += 1;
                let plugin_id = format!("plugin_{}", plugin_counter);
                let plugin_name = extract_attr(plug_attrs, "name").unwrap_or_else(|| format!("Option {}", plugins.len() + 1));
                let description = extract_tag_text(plug_content, "description").unwrap_or_default();

                let image = {
                    let re_p_img = Regex::new(r#"(?is)<image\b([^>]*?)(?:/>|>(.*?)</image>)"#).unwrap();
                    re_p_img.captures(plug_content).and_then(|c| extract_attr(&c[1], "path"))
                };

                let type_descriptor = {
                    let td_content = extract_tag_blocks(plug_content, "typeDescriptor")
                        .into_iter()
                        .next()
                        .map(|(_, inner)| inner)
                        .unwrap_or_else(|| plug_content.to_string());
                    let re_default = Regex::new(r#"(?is)<defaultType\b([^>]*?)(?:/>|>(.*?)</defaultType>)"#).unwrap();
                    let re_t = Regex::new(r#"(?is)<type\b([^>]*?)(?:/>|>(.*?)</type>)"#).unwrap();
                    re_default
                        .captures(&td_content)
                        .and_then(|c| extract_attr(&c[1], "name"))
                        .or_else(|| {
                            re_t.captures(&td_content)
                                .and_then(|c| extract_attr(&c[1], "name"))
                        })
                        .unwrap_or_else(|| "Optional".to_string())
                };

                // Files within plugin
                let mut files = Vec::new();
                for (_f_attrs, f_content) in extract_tag_blocks(plug_content, "files") {
                    files.extend(parse_file_entries(&f_content));
                }

                // Condition flags set by this plugin
                let mut condition_flags = Vec::new();
                for (_cf_attrs, cf_content) in extract_tag_blocks(plug_content, "conditionFlags") {
                    let re_flag = Regex::new(r#"(?is)<flag\b([^>]*)>(.*?)</flag>"#).unwrap();
                    for cap_f in re_flag.captures_iter(&cf_content) {
                        let f_attrs = &cap_f[1];
                        let f_val = cap_f[2].trim().to_string();
                        if let Some(f_name) = extract_attr(f_attrs, "name") {
                            condition_flags.push(FomodFlag {
                                name: f_name,
                                value: f_val,
                            });
                        }
                    }
                }

                plugins.push(FomodPlugin {
                    id: plugin_id,
                    name: plugin_name,
                    description,
                    image,
                    image_base64: None,
                    type_descriptor,
                    files,
                    condition_flags,
                });
            }

            groups.push(FomodGroup {
                name: group_name,
                group_type,
                plugins,
            });
        }

        install_steps.push(FomodStep {
            name: step_name,
            visible,
            groups,
        });
    }

    // 3. Conditional File Installs (Matrix)
    let mut conditional_file_installs = Vec::new();
    for (_pats_attrs, pats_content) in extract_tag_blocks(xml, "conditionalFileInstalls") {
        let re_pat = Regex::new(r#"(?is)<pattern\b[^>]*>(.*?)</pattern>"#).unwrap();
        for cap_p in re_pat.captures_iter(&pats_content) {
            let pat_content = &cap_p[1];

            // Dependencies
            let mut dep_vis = FomodVisibility::default();
            for (d_attrs, d_content) in extract_tag_blocks(pat_content, "dependencies") {
                dep_vis.operator = extract_attr(&d_attrs, "operator").unwrap_or_else(|| "And".to_string());
                let re_dep = Regex::new(r#"(?is)<flagDependency\b([^>]*?)(?:/>|>(.*?)</flagDependency>)"#).unwrap();
                for cap_d in re_dep.captures_iter(&d_content) {
                    let attrs = &cap_d[1];
                    let flag = extract_attr(attrs, "flag").unwrap_or_default();
                    let value = extract_attr(attrs, "value").unwrap_or_default();
                    if !flag.is_empty() {
                        dep_vis.flag_dependencies.push(FomodFlagDependency { flag, value });
                    }
                }
            }

            // Files
            let mut pat_files = Vec::new();
            for (_pf_attrs, pf_content) in extract_tag_blocks(pat_content, "files") {
                pat_files.extend(parse_file_entries(&pf_content));
            }

            conditional_file_installs.push(FomodPattern {
                dependencies: dep_vis,
                files: pat_files,
            });
        }
    }

    Ok(FomodConfig {
        module_name,
        module_image,
        info: None,
        required_install_files,
        install_steps,
        conditional_file_installs,
        banner_base64: None,
    })
}



