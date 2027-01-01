//! Rows with right-to-left text, as they are shown.

use super::*;

/// `text` as its row shows it, one cell for each character.
fn shown(text: &str) -> String {
    let cells: Vec<Cell> = text
        .chars()
        .map(|c| Cell {
            c,
            ..Cell::default()
        })
        .collect();
    let cells: Vec<&Cell> = cells.iter().collect();
    let Some(order) = Order::of(&cells) else {
        return text.to_owned();
    };
    for at in 0..cells.len() {
        assert_eq!(order.cell(order.column(at)), at);
    }
    (0..cells.len()).map(|at| cells[order.cell(at)].c).collect()
}

#[test]
fn only_right_to_left_text_is_reversed() {
    assert_eq!(shown("ls červený 漢字"), "ls červený 漢字");
    assert_eq!(shown("$ cat שלום.txt"), "$ cat םולש.txt");
    assert_eq!(shown("סעיף 12 א"), "א 12 ףיעס");
}

#[test]
fn columns_and_borders_stay_in_place() {
    assert_eq!(shown("│אב│גד│"), "│בא│דג│");
    assert_eq!(shown("אב  גד"), "בא  דג");
}

#[test]
fn wide_characters_keep_their_halves_together() {
    let mut cells = vec![Cell::default(); 4];
    for (cell, c) in cells.iter_mut().zip(['א', '１', ' ', 'ב']) {
        cell.c = c;
    }
    cells[1].flags = Flags::WIDE_CHAR;
    cells[2].flags = Flags::WIDE_CHAR_SPACER;
    let order = Order::of(&cells.iter().collect::<Vec<_>>()).unwrap();
    assert_eq!(order.column(0), 3);
    assert_eq!(order.column(3), 0);
    assert_eq!((order.column(1), order.column(2)), (1, 2));
}
