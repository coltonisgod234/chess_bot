use pleco::Piece;
use super::Score;

pub const EMPTY: [Score; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0,
];

const fn invert_encouragement_table(input: [Score; 64]) -> [Score; 64] {
    [
        input[56], input[57], input[58], input[59], input[60], input[61], input[62], input[63],
        input[48], input[49], input[50], input[51], input[52], input[53], input[54], input[55],
        input[40], input[41], input[42], input[43], input[44], input[45], input[46], input[47],
        input[32], input[33], input[34], input[35], input[36], input[37], input[38], input[39],
        input[24], input[25], input[26], input[27], input[28], input[29], input[30], input[31],
        input[16], input[17], input[18], input[19], input[20], input[21], input[22], input[23],
        input[8],  input[9],  input[10], input[11], input[12], input[13], input[14], input[15],
        input[0],  input[1],  input[2],  input[3],  input[4],  input[5],  input[6],  input[7],
    ]
}

// ENDGAME PAWN
pub const ENDGAME_PAWN_SQUARES_WHITE: [Score; 64] = [
    100, 100, 100, 100, 100, 100, 100, 100,
    90, 90, 90, 90, 90, 90, 90, 90,
    80, 80, 80, 80, 80, 80, 80, 80,
    70, 70, 70, 70, 70, 70, 70, 70,
    60, 60, 60, 60, 60, 60, 60, 60,
    50, 50, 50, 50, 50, 50, 50, 50,
    40, 40, 40, 40, 40, 40, 40, 40,
    30, 30, 30, 30, 30, 30, 30, 30,
];
pub const ENDGAME_PAWN_SQUARES_BLACK: [Score; 64] = invert_encouragement_table(ENDGAME_PAWN_SQUARES_WHITE);

pub const EARLYGAME_PAWN_SQUARES_WHITE: [Score; 64] = [
    000, 000, 000, 000, 000, 000, 000, 000,
    000, 000, 000, 000, 000, 000, 000, 000,
    000, 000, 050, 000, 000, 000, 050, 000,
    000, 050, 060, 050, 000, 050, 060, 050,
    050, 060, 100, 060, 050, 060, 100, 060,
    060, 100, 060, 100, 060, 100, 060, 100,
    100, 060, 050, 060, 100, 060, 050, 060,
    000, 000, 000, 000, 000, 000, 000, 000,
];
pub const EARLYGAME_PAWN_SQUARES_BLACK: [Score; 64] = invert_encouragement_table(EARLYGAME_PAWN_SQUARES_WHITE);

// BISHOP TABLES
pub const ENDGAME_BISHOP_SQUARES_WHITE: [Score; 64] = [
    100, 100, 100, 100, 100, 100, 100, 100,
    90, 90, 90, 90, 90, 90, 90, 90,
    80, 80, 80, 80, 80, 80, 80, 80,
    70, 70, 70, 70, 70, 70, 70, 70,
    60, 60, 60, 60, 60, 60, 60, 60,
    50, 50, 50, 50, 50, 50, 50, 50,
    40, 40, 40, 40, 40, 40, 40, 40,
    30, 30, 30, 30, 30, 30, 30, 30,
];
pub const ENDGAME_BISHOP_SQUARES_BLACK: [Score; 64] = invert_encouragement_table(ENDGAME_BISHOP_SQUARES_WHITE);

pub const ERALYGAME_BISHOP_SQUARES_WHITE: [Score; 64] = [
    000, 000, 000, 000, 000, 000, 000, 000,
    000, 000, 000, 000, 000, 000, 000, 000,
    000, 000, 050, 000, 000, 000, 050, 000,
    000, 050, 060, 050, 000, 050, 060, 050,
    050, 060, 100, 060, 050, 060, 100, 060,
    060, 100, 060, 100, 060, 100, 060, 100,
    100, 060, 050, 060, 100, 060, 050, 060,
    000, 000, 000, 000, 000, 000, 000, 000,
];
pub const ERALYGAME_BISHOP_SQUARES_BLACK: [Score; 64] = invert_encouragement_table(ERALYGAME_BISHOP_SQUARES_WHITE);

pub fn endgame_piece(piece: &Piece, sq: u8) -> Score {
    return match piece {
        Piece::BlackPawn => ENDGAME_PAWN_SQUARES_BLACK[sq as usize],
        Piece::WhitePawn => ENDGAME_PAWN_SQUARES_WHITE[sq as usize],
        _ => 0
    }
}

pub fn earlygame_piece(piece: &Piece, sq: u8) -> Score {
    return match piece {
        Piece::BlackPawn => EARLYGAME_PAWN_SQUARES_BLACK[sq as usize],
        Piece::WhitePawn => EARLYGAME_PAWN_SQUARES_WHITE[sq as usize],
        _ => 0
    }
}