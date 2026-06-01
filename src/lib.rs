pub fn search(search_string: &String, contents: String) -> Vec<String> {
    contents
        .split("\n")
        .filter_map(|x| {
            if !x.contains(search_string.as_str()) {
                return None;
            }

            Some(x.to_string())
        })
        .collect()
}

pub fn color_search_match(search_string: &String, search_match: &String) -> String {
    search_match.replace(
        search_string,
        format!("\x1b[31m{search_string}\x1b[0m").as_str(),
    )
}

pub fn format_search_match(search_string: &String, matches: &mut Vec<String>) -> Vec<String> {
    matches
        .iter()
        .map(|x| color_search_match(search_string, x))
        .collect()
}
