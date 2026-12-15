use regex::Regex;
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub fn split_front_matter(text: &str) -> (Value, String) {
    let re = Regex::new(r"(?s)\A---\r?\n(.*?)\r?\n---\r?\n").unwrap();
    if let Some(caps) = re.captures(text) {
        let raw_yaml = caps.get(1).unwrap().as_str();
        let end_idx = caps.get(0).unwrap().end();
        let body = &text[end_idx..];
        let val: Value = serde_yaml::from_str(raw_yaml).unwrap_or(Value::Object(Map::new()));
        (val, body.to_string())
    } else {
        (Value::Object(Map::new()), text.to_string())
    }
}

pub fn deep_merge(base: &mut Value, override_val: &Value) {
    match (base, override_val) {
        (Value::Object(base_map), Value::Object(over_map)) => {
            for (k, v) in over_map {
                if let Some(base_entry) = base_map.get_mut(k) {
                    deep_merge(base_entry, v);
                } else {
                    base_map.insert(k.clone(), v.clone());
                }
            }
        }
        (base_slot, over_val) => {
            *base_slot = over_val.clone();
        }
    }
}

pub fn set_nested_value(data: &mut Value, dotted_key: &str, value: &str) {
    if !data.is_object() {
        *data = Value::Object(Map::new());
    }
    let parts: Vec<&str> = dotted_key.split('.').collect();
    let mut current = data;

    for &part in &parts[..parts.len() - 1] {
        if !current.is_object() {
            *current = Value::Object(Map::new());
        }
        current = current
            .as_object_mut()
            .unwrap()
            .entry(part)
            .or_insert_with(|| Value::Object(Map::new()));
    }

    if let Some(last) = parts.last() {
        if let Some(map) = current.as_object_mut() {
            let parsed_val = serde_json::from_str::<Value>(value)
                .unwrap_or_else(|_| Value::String(value.to_string()));
            map.insert(last.to_string(), parsed_val);
        }
    }
}

pub fn load_data_files(paths: &[PathBuf], verbose: bool) -> Result<Value, String> {
    let mut merged = Value::Object(Map::new());
    for p in paths {
        if !p.exists() {
            return Err(format!("Data-файл не знайдено: {}", p.display()));
        }
        let content = fs::read_to_string(p)
            .map_err(|e| format!("Не вдалося прочитати {}: {}", p.display(), e))?;
        let chunk: Value = serde_yaml::from_str(&content)
            .map_err(|e| format!("Помилка YAML у {}: {}", p.display(), e))?;
        if verbose {
            println!("  [v] Завантажено data-файл: {}", p.display());
        }
        deep_merge(&mut merged, &chunk);
    }
    Ok(merged)
}

pub fn render_template(
    template_path: &Path,
    data_paths: &[PathBuf],
    cli_vars: &[String],
    keep_md: Option<&Path>,
    verbose: bool,
) -> Result<String, String> {
    if verbose {
        println!("  [v] Зчитування шаблону: {}", template_path.display());
    }
    let raw = fs::read_to_string(template_path)
        .map_err(|e| format!("Не вдалося відкрити {}: {}", template_path.display(), e))?;

    let (mut context, body) = split_front_matter(&raw);
    if verbose && context.is_object() && !context.as_object().unwrap().is_empty() {
        let keys: Vec<String> = context.as_object().unwrap().keys().cloned().collect();
        println!("  [v] Front matter містить дефолтні змінні: {:?}", keys);
    }

    let ext_data = load_data_files(data_paths, verbose)?;
    deep_merge(&mut context, &ext_data);

    for pair in cli_vars {
        if let Some((k, v)) = pair.split_once('=') {
            if verbose {
                println!("  [v] CLI оверрайд змінної: {} = {}", k.trim(), v.trim());
            }
            set_nested_value(&mut context, k.trim(), v.trim());
        }
    }

    let mut env = minijinja::Environment::new();
    env.set_trim_blocks(true);
    env.set_lstrip_blocks(true);

    let t_start = std::time::Instant::now();
    let rendered = env
        .render_str(&body, &context)
        .map_err(|e| format!("Помилка шаблонізації Jinja2: {}", e))?;

    if verbose {
        println!("  [v] Шаблонізація Jinja2 виконана за {:?}", t_start.elapsed());
    }

    if let Some(keep_path) = keep_md {
        if let Some(parent) = keep_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::write(keep_path, &rendered)
            .map_err(|e| format!("Не вдалося зберегти {}: {}", keep_path.display(), e))?;
        if verbose {
            println!("  [v] Заповнений MD збережено: {}", keep_path.display());
        }
    }

    Ok(rendered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_front_matter_and_deep_merge() {
        let md = "---\ntitle: Default\nclient:\n  name: Base\n  city: Kyiv\n---\n# {{ title }}\n{{ client.name }}";
        let (mut base, body) = split_front_matter(md);
        assert!(body.starts_with("# {{ title }}"));
        let over: Value = serde_yaml::from_str("client:\n  name: Override").unwrap();
        deep_merge(&mut base, &over);
        assert_eq!(base["client"]["name"], "Override");
        assert_eq!(base["client"]["city"], "Kyiv");
    }

    #[test]
    fn test_set_nested_value_and_render_template() {
        let tmp_dir = std::env::temp_dir().join(format!("md2docx_tpl_test_{}", std::process::id()));
        fs::create_dir_all(&tmp_dir).unwrap();
        let md_path = tmp_dir.join("tpl.md");
        let yaml_path = tmp_dir.join("data.yaml");
        let keep_path = tmp_dir.join("out.md");

        fs::write(&md_path, "---\ntitle: Init\n---\n{{ title }} - {{ client.name }}").unwrap();
        fs::write(&yaml_path, "client:\n  name: YAML_Name\n").unwrap();

        let vars = vec!["client.name=CLI_Name".to_string()];
        let rendered = render_template(&md_path, &[yaml_path], &vars, Some(&keep_path), false).unwrap();
        assert_eq!(rendered.trim(), "Init - CLI_Name");
        assert!(keep_path.exists());

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
