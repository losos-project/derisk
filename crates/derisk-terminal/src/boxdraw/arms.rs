//! Which arms each line character has, and how heavy each one is.

/// How heavy one arm of a line character is.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum W {
    N,
    L,
    H,
    D,
}

use W::{D, H, L, N};

/// Up, right, down, left, for U+2500 to U+257F; `None` for the diagonals.
/// Dashed lines are drawn solid.
pub(super) fn arms(c: char) -> Option<[W; 4]> {
    let i = (c as u32).checked_sub(0x2500)?;
    const T: [[W; 4]; 0x80] = [
        [N, L, N, L],
        [N, H, N, H],
        [L, N, L, N],
        [H, N, H, N], // ─━│┃
        [N, L, N, L],
        [N, H, N, H],
        [L, N, L, N],
        [H, N, H, N], // ┄┅┆┇
        [N, L, N, L],
        [N, H, N, H],
        [L, N, L, N],
        [H, N, H, N], // ┈┉┊┋
        [N, L, L, N],
        [N, H, L, N],
        [N, L, H, N],
        [N, H, H, N], // ┌┍┎┏
        [N, N, L, L],
        [N, N, L, H],
        [N, N, H, L],
        [N, N, H, H], // ┐┑┒┓
        [L, L, N, N],
        [L, H, N, N],
        [H, L, N, N],
        [H, H, N, N], // └┕┖┗
        [L, N, N, L],
        [L, N, N, H],
        [H, N, N, L],
        [H, N, N, H], // ┘┙┚┛
        [L, L, L, N],
        [L, H, L, N],
        [H, L, L, N],
        [L, L, H, N], // ├┝┞┟
        [H, L, H, N],
        [H, H, L, N],
        [L, H, H, N],
        [H, H, H, N], // ┠┡┢┣
        [L, N, L, L],
        [L, N, L, H],
        [H, N, L, L],
        [L, N, H, L], // ┤┥┦┧
        [H, N, H, L],
        [H, N, L, H],
        [L, N, H, H],
        [H, N, H, H], // ┨┩┪┫
        [N, L, L, L],
        [N, L, L, H],
        [N, H, L, L],
        [N, H, L, H], // ┬┭┮┯
        [N, L, H, L],
        [N, L, H, H],
        [N, H, H, L],
        [N, H, H, H], // ┰┱┲┳
        [L, L, N, L],
        [L, L, N, H],
        [L, H, N, L],
        [L, H, N, H], // ┴┵┶┷
        [H, L, N, L],
        [H, L, N, H],
        [H, H, N, L],
        [H, H, N, H], // ┸┹┺┻
        [L, L, L, L],
        [L, L, L, H],
        [L, H, L, L],
        [L, H, L, H], // ┼┽┾┿
        [H, L, L, L],
        [L, L, H, L],
        [H, L, H, L],
        [H, L, L, H], // ╀╁╂╃
        [H, H, L, L],
        [L, L, H, H],
        [L, H, H, L],
        [H, H, L, H], // ╄╅╆╇
        [L, H, H, H],
        [H, L, H, H],
        [H, H, H, L],
        [H, H, H, H], // ╈╉╊╋
        [N, L, N, L],
        [N, H, N, H],
        [L, N, L, N],
        [H, N, H, N], // ╌╍╎╏
        [N, D, N, D],
        [D, N, D, N],
        [N, D, L, N],
        [N, L, D, N], // ═║╒╓
        [N, D, D, N],
        [N, N, L, D],
        [N, N, D, L],
        [N, N, D, D], // ╔╕╖╗
        [L, D, N, N],
        [D, L, N, N],
        [D, D, N, N],
        [L, N, N, D], // ╘╙╚╛
        [D, N, N, L],
        [D, N, N, D],
        [L, D, L, N],
        [D, L, D, N], // ╜╝╞╟
        [D, D, D, N],
        [L, N, L, D],
        [D, N, D, L],
        [D, N, D, D], // ╠╡╢╣
        [N, D, L, D],
        [N, L, D, L],
        [N, D, D, D],
        [L, D, N, D], // ╤╥╦╧
        [D, L, N, L],
        [D, D, N, D],
        [L, D, L, D],
        [D, L, D, L], // ╨╩╪╫
        [D, D, D, D],
        [N, L, L, N],
        [N, N, L, L],
        [L, N, N, L], // ╬╭╮╯
        [L, L, N, N],
        [N, N, N, N],
        [N, N, N, N],
        [N, N, N, N], // ╰╱╲╳
        [N, N, N, L],
        [L, N, N, N],
        [N, L, N, N],
        [N, N, L, N], // ╴╵╶╷
        [N, N, N, H],
        [H, N, N, N],
        [N, H, N, N],
        [N, N, H, N], // ╸╹╺╻
        [N, H, N, L],
        [L, N, H, N],
        [N, L, N, H],
        [H, N, L, N], // ╼╽╾╿
    ];
    let arms = *T.get(i as usize)?;
    (arms != [N; 4]).then_some(arms)
}
