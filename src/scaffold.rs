use std::{env, fs};

const YEAR: u16 = 2026;
const TEMPLATE: &str = include_str!("../template.rs");

pub fn new_day(day: Option<u8>) {
    let mut days: Vec<u8> = fs::read_dir("src/solutions")
        .unwrap()
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            name.strip_prefix("day")?.strip_suffix(".rs")?.parse().ok()
        })
        .collect();
    days.sort();

    let day = day.unwrap_or(days.last().map_or(1, |d| d + 1));
    let path = format!("src/solutions/day{day:02}.rs");

    if days.contains(&day) {
        println!("{path} already exists.");
    } else {
        let Some(page) = fetch(&day.to_string(), None) else {
            println!("Couldn't load day {day}. It might not be out yet.");
            return;
        };
        let title = between(&page, &format!("--- Day {day}: "), " ---").unwrap_or_default();
        let example = between(&page, "<pre><code>", "</code></pre>").unwrap_or_default();

        let code = TEMPLATE
            .replace("{title}", &strip_html(title))
            .replace("{example}", strip_html(example).trim_end());
        fs::write(&path, code).unwrap();

        days.push(day);
        days.sort();
        fs::write("src/solutions/mod.rs", registry(&days)).unwrap();
        println!("Created {path}.");
    }

    let input = format!("inputs/day{day:02}.txt");
    if fs::exists(&input).unwrap() {
        return;
    }

    match env::var("AOC_SESSION") {
        Ok(session) => {
            let data =
                fetch(&format!("{day}/input"), Some(&session)).expect("Couldn't download input.");
            fs::create_dir_all("inputs").unwrap();
            fs::write(&input, data).unwrap();
            println!("Downloaded {input}.");
        }
        Err(_) => println!("Set AOC_SESSION to download inputs."),
    }
}

fn fetch(path: &str, session: Option<&str>) -> Option<String> {
    let mut request = ureq::get(format!("https://adventofcode.com/{YEAR}/day/{path}"))
        .header("User-Agent", "personal advent of code runner");
    if let Some(session) = session {
        request = request.header("Cookie", format!("session={session}"));
    }
    request.call().ok()?.body_mut().read_to_string().ok()
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(start)?;
    Some(rest.split_once(end)?.0)
}

fn strip_html(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn registry(days: &[u8]) -> String {
    let mut out = String::new();
    for day in days {
        out += &format!("pub mod day{day:02};\n");
    }
    out += "\nuse crate::{Runner, run};\n\npub const DAYS: &[(u8, Runner)] = &[\n";
    for day in days {
        out += &format!("    ({day}, run::<day{day:02}::Day>),\n");
    }
    out + "];\n"
}
