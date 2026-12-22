fn groups(s: &str) -> Vec<&str> {
    let mut v = vec![];
    let (mut start, mut lev, mut quote, mut esc) = (0, 0, false, false);
    for (i, b) in s.bytes().enumerate() {
        if esc {
            esc = false;
            continue;
        }
        if quote && b == 92 {
            esc = true;
            continue;
        }
        if b == 34 {
            quote = !quote
        }
        if quote {
            continue;
        }
        match b {
            40 => {
                if lev == 1 {
                    start = i
                }
                lev += 1
            }
            41 => {
                lev -= 1;
                if lev == 1 {
                    v.push(&s[start..=i])
                }
            }
            _ => {}
        }
    }
    assert_eq!(lev, 0);
    v
}
fn sub<'a>(s: &'a str, k: &str) -> &'a str {
    let pref = format!("({k}");
    groups(s)
        .into_iter()
        .find(|x| x.starts_with(&pref))
        .unwrap_or("")
}
fn prop<'a>(s: &'a str, k: &str) -> &'a str {
    sub(s, &format!("property \"{k}\" "))
        .split('"')
        .nth(3)
        .unwrap_or("")
}
fn nums(s: &str) -> Vec<f64> {
    s.split(|c: char| c.is_whitespace() || c == ')' || c == '(')
        .filter_map(|x| x.parse().ok())
        .collect()
}
fn loc(s: &str) -> (f64, f64) {
    let a = nums(sub(s, "at "));
    (a[0], a[1])
}
fn read(s: &str) -> String {
    fs::read_to_string(s).unwrap()
}
