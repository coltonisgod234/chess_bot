use pleco::{Board, PieceType, Player};
use super::squares;

pub type Score = i64;

const PAWN_VALUE: Score = 100;
const KNIGHT_VALUE: Score = 300;
const BISHOP_VALUE: Score = 400;
const ROOK_VALUE: Score = 500;
const QUEEN_VALUE: Score = 100000000;
const US_IN_CHECK: Score = -1000;
const THEM_IN_CHECK: Score = 600;

const CHECKMATE: Score = 1_000_000_000;

pub fn evaluate(board: &Board, colour: Player) -> Score {
    let mut my_score = 0;
    let mut opponent_score = 0;

    // material
    my_score += scan_board(board, colour);
    opponent_score += scan_board(board, colour.other_player());

    // check
    my_score += check_for_checks(board);

    return my_score - opponent_score
}

fn check_for_checks(board: &Board) -> Score {
    // ALWAYS pick moves that result in checkmate
    if board.checkmate() {
        return CHECKMATE
    }
    
    let mut final_score = 0;

    if board.in_check() {
        final_score += US_IN_CHECK;
    }

    if board.in_check() {
        final_score += THEM_IN_CHECK;
    }

    return final_score
}

const ENDGAME_THRESHOLD: u8 = 6;
/// Evaluate all pieces for the given player
pub fn scan_board(board: &Board, colour: Player) -> Score {
    let mut score: Score = 0;

    // Count total pieces on the board
    let num_pieces = board.count_all_pieces();

    // Iterate over all squares
    for sq in 0..64 {
        let piece = board.piece_at_sq(pleco::SQ(sq));
        if piece.player() != Some(colour) {
            continue;
        }

        // Base material value
        let mut value: Score = match piece.type_of() {
            PieceType::P => PAWN_VALUE,
            PieceType::N => KNIGHT_VALUE,
            PieceType::B => BISHOP_VALUE,
            PieceType::R => ROOK_VALUE,
            PieceType::Q => QUEEN_VALUE,
            PieceType::K => 0,
            PieceType::None => 0,
            PieceType::All => 0,
        };

        // Positional bonus
        if num_pieces < ENDGAME_THRESHOLD {
            value += squares::endgame_piece(&piece, sq);
        } else {
            value += squares::earlygame_piece(&piece, sq);
        }

        score += value;
    }

    return score
}