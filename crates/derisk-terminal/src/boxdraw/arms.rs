//! Which arms each line character has, and how heavy each one is.

/// How heavy one arm of a line character is.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum W {
    /// There is none.
    N,
    /// Light.
    L,
    /// Heavy.
    H,
    /// Double.
    D,
}

/// Up, right, down, left, for U+2500 to U+257F; `None` for the diagonals.
/// Dashed lines are drawn solid.
pub(super) fn arms(c: char) -> Option<[W; 4]> {
    let place = usize::try_from(u32::from(c).checked_sub(0x2500)?).ok()?;
    // Four characters to a line, each as the weights of its four arms.
    let fours = [
        "NLNL NHNH LNLN HNHN", // ─━│┃
        "NLNL NHNH LNLN HNHN", // ┄┅┆┇
        "NLNL NHNH LNLN HNHN", // ┈┉┊┋
        "NLLN NHLN NLHN NHHN", // ┌┍┎┏
        "NNLL NNLH NNHL NNHH", // ┐┑┒┓
        "LLNN LHNN HLNN HHNN", // └┕┖┗
        "LNNL LNNH HNNL HNNH", // ┘┙┚┛
        "LLLN LHLN HLLN LLHN", // ├┝┞┟
        "HLHN HHLN LHHN HHHN", // ┠┡┢┣
        "LNLL LNLH HNLL LNHL", // ┤┥┦┧
        "HNHL HNLH LNHH HNHH", // ┨┩┪┫
        "NLLL NLLH NHLL NHLH", // ┬┭┮┯
        "NLHL NLHH NHHL NHHH", // ┰┱┲┳
        "LLNL LLNH LHNL LHNH", // ┴┵┶┷
        "HLNL HLNH HHNL HHNH", // ┸┹┺┻
        "LLLL LLLH LHLL LHLH", // ┼┽┾┿
        "HLLL LLHL HLHL HLLH", // ╀╁╂╃
        "HHLL LLHH LHHL HHLH", // ╄╅╆╇
        "LHHH HLHH HHHL HHHH", // ╈╉╊╋
        "NLNL NHNH LNLN HNHN", // ╌╍╎╏
        "NDND DNDN NDLN NLDN", // ═║╒╓
        "NDDN NNLD NNDL NNDD", // ╔╕╖╗
        "LDNN DLNN DDNN LNND", // ╘╙╚╛
        "DNNL DNND LDLN DLDN", // ╜╝╞╟
        "DDDN LNLD DNDL DNDD", // ╠╡╢╣
        "NDLD NLDL NDDD LDND", // ╤╥╦╧
        "DLNL DDND LDLD DLDL", // ╨╩╪╫
        "DDDD NLLN NNLL LNNL", // ╬╭╮╯
        "LLNN NNNN NNNN NNNN", // ╰╱╲╳
        "NNNL LNNN NLNN NNLN", // ╴╵╶╷
        "NNNH HNNN NHNN NNHN", // ╸╹╺╻
        "NHNL LNHN NLNH HNLN", // ╼╽╾╿
    ];
    let word = fours.get(place / 4)?.split(' ').nth(place % 4)?;
    let mut arms = [W::N; 4];
    for (arm, letter) in arms.iter_mut().zip(word.chars()) {
        *arm = match letter {
            'L' => W::L,
            'H' => W::H,
            'D' => W::D,
            _ => W::N,
        };
    }
    (arms != [W::N; 4]).then_some(arms)
}
