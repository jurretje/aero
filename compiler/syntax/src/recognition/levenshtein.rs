
pub fn levenshtein(expected: &str, actual: &str) -> usize {
    let a: Vec<char> = expected.chars().collect();
    let b: Vec<char> = actual.chars().collect();

    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0; b.len() + 1];

    for (i, &ca) in a.iter().enumerate() {
        current[0] = i + 1;

        for (j, &cb) in b.iter().enumerate() {
            let sub = previous[j] + usize::from(ca != cb);

            let insertion = current[j] + 1;
            let deletion = previous[j + 1] + 1;
            current[j + 1] = sub.min(insertion).min(deletion)
        }

        std::mem::swap(&mut previous, &mut current);
    }

    previous[b.len()]
}
