// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const WORKING_SHAPES: [&str; 4] = ["本机", "前端会话", "这台机器", "落地记录"];

const SWALLOWED: [&str; 2] = ["版本机", "请人裁"];

const ADDRESSEE_SHAPES: [&str; 10] = [
    "待人裁",
    "立场归人",
    "这一步我不做",
    "裁决",
    "裁定",
    "人裁",
    "自裁",
    "改判",
    "原判",
    "判据",
];

#[must_use]
pub(super) fn working_record(line: &str) -> Option<&'static str> {
    let swallowed: String = SWALLOWED
        .iter()
        .fold(line.to_owned(), |text, word| text.replace(word, "———"));
    if numbered_sitting(&swallowed) {
        return Some("会话 <n>");
    }
    if plan_label(line) {
        return Some("roadmap <label>");
    }
    WORKING_SHAPES
        .iter()
        .chain(ADDRESSEE_SHAPES.iter())
        .find(|shape| swallowed.contains(**shape))
        .copied()
}

fn numbered_sitting(line: &str) -> bool {
    let glyphs: Vec<char> = line.chars().collect();
    glyphs
        .windows(4)
        .any(|window| matches!(window, ['会', '话', ' ', digit] if digit.is_ascii_digit()))
        && !glyphs.windows(5).any(|window| {
            matches!(window, ['会', '话', ' ', first, second]
            if first.is_ascii_digit() && second.is_ascii_digit())
        })
}

const PLAN_WORD: &str = "roadmap";

fn plan_label(line: &str) -> bool {
    let glyphs: Vec<char> = line.chars().collect();
    (0..glyphs.len()).any(|at| {
        let inside_a_word = at
            .checked_sub(1)
            .and_then(|before| glyphs.get(before))
            .is_some_and(char::is_ascii_alphanumeric);
        !inside_a_word && glyphs.get(at..).is_some_and(opens_with_a_plan_label)
    })
}

fn opens_with_a_plan_label(rest: &[char]) -> bool {
    let (Some(word), Some(after)) = (rest.get(..PLAN_WORD.len()), rest.get(PLAN_WORD.len()..))
    else {
        return false;
    };
    let named = word
        .iter()
        .zip(PLAN_WORD.chars())
        .all(|(glyph, letter)| glyph.to_ascii_lowercase() == letter);
    let spaces = after.iter().take_while(|glyph| **glyph == ' ').count();
    named && spaces > 0 && after.get(spaces..).is_some_and(is_a_plan_label)
}

fn is_a_plan_label(label: &[char]) -> bool {
    let capitals = label
        .iter()
        .take_while(|glyph| glyph.is_ascii_uppercase())
        .count();
    label.first() == Some(&'\u{a7}')
        || ((1..=3).contains(&capitals) && label.get(capitals).is_some_and(char::is_ascii_digit))
}

#[cfg(test)]
mod tests {
    use super::working_record;

    #[test]
    fn a_plan_label_is_a_working_record() {
        let cited = [
            "oldest first (Roadmap M2, the pure lane wait).",
            "folded away (roadmap S1-3);",
            "read and written whole (refrain roadmap Q10, 3-9)",
            "交给 Mayor（roadmap §7）",
            "吞吐台（roadmap TP1）",
        ];
        assert_eq!(cited.map(working_record), [Some("roadmap <label>"); 5]);
    }
}
