pub(crate) fn placeholder(name: &str) -> String {
    format!("<{name}>")
}

pub(crate) fn placeholder_in_words(text: &str) -> Option<String> {
    let name = text.strip_prefix('<')?.strip_suffix('>')?;

    (!name.is_empty() && !name.contains(['<', '>'])).then(|| format!("placeholder {name}"))
}
