pub const PAGE_WIDTH: usize = 210;
pub const PAGE_HEIGHT: usize = 297;

pub fn whole_page(part_count: usize) -> String {
    page(part_count, |_| true)
}

pub fn single_part(part_count: usize, visible_part: usize) -> String {
    page(part_count, |part| part == visible_part)
}

fn monster(part_count: usize) -> &'static str {
    match part_count {
        1 => "",
        4 => r##"<use href="#monster-with-hat"/>"##,
        _ => r##"<use href="#monster"/>"##,
    }
}

fn page(part_count: usize, is_visible: impl Fn(usize) -> bool) -> String {
    let monster = monster(part_count);
    let part_height = PAGE_HEIGHT as f64 / part_count as f64;
    let top = |part: usize| part as f64 * part_height;

    let covers: String = (0..part_count)
        .filter(|&part| !is_visible(part))
        .map(|part| format!(r##"<rect class="cover" y="{}" width="{PAGE_WIDTH}" height="{part_height}"/>"##, top(part)))
        .collect();
    let folds: String =
        (1..part_count).map(|part| format!(r##"<path class="fold" d="M0 {}H{PAGE_WIDTH}"/>"##, top(part))).collect();

    format!(r##"<svg class="page" viewBox="0 0 {PAGE_WIDTH} {PAGE_HEIGHT}">{monster}{covers}{folds}</svg>"##)
}
