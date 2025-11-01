use pleco::{Board, PieceType, Player};
use super::squares;

pub type Score = i64;

const PAWN_VALUE: Score = 100;
const KNIGHT_VALUE: Score = 300;
const BISHOP_VALUE: Score = 400;
const ROOK_VALUE: Score = 500;
const QUEEN_VALUE: Score = 100000000;
const US_IN_CHECK: Score = -1000;

const CHECKMATE: Score = 1_000_000_000;

pub fn evaluate(board: &mut Board, colour: Player) -> Score {
    let mut my_score = 0;
    let mut opponent_score = 0;

    // material
    my_score += scan_board(board, colour);
    opponent_score += scan_board(board, colour.other_player());

    // check
    my_score += check_for_checks(board);

    return my_score - opponent_score
}

fn check_for_checks(board: &mut Board) -> Score {
    // ALWAYS pick moves that result in checkmate
    if board.checkmate() {
        return CHECKMATE
    }

    let mut final_score = 0;

    if board.in_check() {
        final_score += US_IN_CHECK;
    }

    return final_score
}

const ENDGAME_THRESHOLD: u8 = 5;

#[inline(always)]
pub fn scan_board(board: &Board, colour: Player) -> Score {
    let mut score: Score = 0;
    let num_pieces = board.count_all_pieces();
    let endgame = num_pieces < ENDGAME_THRESHOLD;

    for piece_type in [
        PieceType::P,
        PieceType::N,
        PieceType::B,
        PieceType::R,
        PieceType::Q,
        PieceType::K,
    ] {
        let bb = board.piece_bb(colour, piece_type);
        let mut bb_copy = bb;

        while bb_copy.0 != 0 {
            let sq = bb_copy.0.trailing_zeros() as usize;
            bb_copy &= bb_copy - 1;  // clear least significant bit

            let base_value: Score = match piece_type {
                PieceType::P => PAWN_VALUE,
                PieceType::N => KNIGHT_VALUE,
                PieceType::B => BISHOP_VALUE,
                PieceType::R => ROOK_VALUE,
                PieceType::Q => QUEEN_VALUE,
                _ => 0,
            };

            let positional_bonus = if endgame {
                match (colour, piece_type) {
                    (Player::White, PieceType::Q) => squares::ENDGAME_QUEEN_SQUARES_WHITE[sq],
                    (Player::Black, PieceType::Q) => squares::ENDGAME_QUEEN_SQUARES_BLACK[sq],
                    (Player::White, PieceType::P) => squares::ENDGAME_PAWN_SQUARES_WHITE[sq],
                    (Player::Black, PieceType::P) => squares::ENDGAME_PAWN_SQUARES_BLACK[sq],
                    // …repeat for other pieces
                    _ => 0,
                }
            } else {
                match (colour, piece_type) {
                    (Player::White, PieceType::Q) => squares::EARLYGAME_QUEEN_SQUARES_WHITE[sq],
                    (Player::Black, PieceType::Q) => squares::EARLYGAME_QUEEN_SQUARES_BLACK[sq],
                    (Player::White, PieceType::P) => squares::EARLYGAME_PAWN_SQUARES_WHITE[sq],
                    (Player::Black, PieceType::P) => squares::EARLYGAME_PAWN_SQUARES_BLACK[sq],
                    (Player::Black, PieceType::K) => squares::EARLYGAME_KING_SQUARES_BLACK[sq],
                    (Player::White, PieceType::K) => squares::EARLYGAME_KING_SQUARES_WHITE[sq],
                    // …repeat for other pieces
                    _ => 0,
                }
            };

            score += base_value + positional_bonus;
        }
    }

    return score;
}