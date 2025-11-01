use pleco::{BitMove, Board, MoveList};

use crate::ai::eval::{evaluate, Score};

pub mod eval;
pub mod squares;
pub mod interest;

pub fn negamax(board: &mut Board, depth: u32, mut alpha: Score, beta: Score) -> Score {
    if depth == 0 || board.stalemate() || board.checkmate() {
        return evaluate(board, board.turn());
    }

    let mut best_score: Score = Score::MIN + 1;

    // move ordering
    let mut moves = board.generate_moves();
    moves.sort_by_key(|mv| {
        interest::move_interest(board, mv)
    });

    for mv in board.generate_moves().iter() {
        board.apply_move(*mv);
        let score: Score = -negamax(board, depth - 1, -beta, -alpha);
        board.undo_move();

        // alpha-beta pruning
        if score >= beta {
            return score;  // prune
        }

        if score > best_score {
            best_score = score;
        }

        alpha = std::cmp::max(alpha, score);
    }

    return best_score;
}

pub fn find_best_move(board: &mut Board, depth: u32) -> Option<BitMove> {
    let mut best_move = None;
    let mut best_score: Score = Score::MIN + 1;

    let mut alpha: Score = Score::MIN + 1;
    let beta: Score = Score::MAX - 1;

    for mv in board.generate_moves() {
        board.apply_move(mv);
        let score: Score = -negamax(board, depth - 1, -beta, -alpha);
        board.undo_move();

        if score > best_score {
            best_score = score;
            best_move = Some(mv);
        }

        alpha = std::cmp::max(alpha, score);
    }

    return best_move;
}
