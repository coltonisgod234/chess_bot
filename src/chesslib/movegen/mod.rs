use super::{Board, Move, MoveFlags, Colour, Piece, PieceType};

pub mod rook;
pub mod bishop;
pub mod pawn;
pub mod queen;
pub mod king;
pub mod knight;

// diagonals
pub const UP_LEFT_DIR: isize = 7;
pub const UP_RIGHT_DIR: isize = 9;
pub const DOWN_LEFT_DIR: isize = -9;
pub const DOWN_RIGHT_DIR: isize = 7;

// cardinals
pub const ONE_RANK_UP: isize = 8;
pub const ONE_RANK_DOWN: isize = -8;
pub const ONE_FILE_LEFT: isize = -1;
pub const ONE_FILE_RIGHT: isize = 1;

// 218 is the highest amount of legal moves in a chess position.
pub type MoveList = heapless::Vec<Move, 219, usize>;
// pub type MoveList = Vec<Move>;

#[inline(always)]
pub fn is_on_a_file(n: usize) -> bool {
    return n == 56 ||
        n == 48    ||
        n == 40    ||
        n == 32    ||
        n == 24    ||
        n == 16    ||
        n == 8     ||
        n == 0
}


#[inline(always)]
pub fn is_on_h_file(n: usize) -> bool {
    return n == 63 ||
        n == 55    ||
        n == 47    ||
        n == 39    ||
        n == 31    ||
        n == 23    ||
        n == 15    ||
        n == 7
}

#[inline(always)]
pub fn is_on_8th_rank(n: usize) -> bool {
    return n > 56 && n < 63
}

#[inline(always)]
pub fn is_on_1st_rank(n: usize) -> bool {
    return n > 0 && n < 7
}

#[inline(always)]
pub fn is_on_edge_of_board(n: usize) -> bool {
    return is_on_1st_rank(n) ||
        is_on_8th_rank(n)    ||
        is_on_a_file(n)      ||
        is_on_h_file(n)
}

/// Takes a mutable board, although this board is GUARANTEED to not be mutated in the end.
/// 
/// TODO: switch this to use a heapless::Vec or ArrayVec-like structure
pub fn generate_pseudolegal_moves(b: &Board, c: Colour) -> MoveList {
    let mut legal_moves: MoveList = MoveList::new();

    // RUST ACCEPT MY PROPOSAL: `for let Some(piece) in b.pieces {...}`
    // ugly hack to avoid double-borrows
    for (i, piece) in b.pieces.into_iter().enumerate() {
        // TODO: optimize this
        // sliding pieces
        if let Some(p) = &piece {
            if p.colour != c {
                continue;
            }

            match p.kind {
                PieceType::Pawn => legal_moves.extend(pawn::gen_pawn_moves(b, i as u8, p)),
                PieceType::Rook => legal_moves.extend(rook::generate_rook_pseudolegals(b, i as u8, p)),
                PieceType::Bishop => legal_moves.extend(bishop::generate_bishop_pseudolegals(b, i as u8, p)),
                PieceType::Queen => legal_moves.extend(queen::generate_queen_pseudolegals(b, i as u8, p)),
                PieceType::King => legal_moves.extend(king::generate_king_pseudolegals(b, i as u8, p)),
                PieceType::Knight => legal_moves.extend(knight::generate_knight_pseudolegals(b, i as u8, p)),
            }
        } else {
            continue;
        }
    }

    return legal_moves
}

pub fn generate_legal_moves(b: &mut Board, c: Colour) -> MoveList {
    let pseudolegal_moves: MoveList = generate_pseudolegal_moves(b, c);
    let mut legal_moves: MoveList = MoveList::new();

    for m in pseudolegal_moves {
        b.apply_move(m);

        // make sure we're not in check or checkmate
        if b.is_in_check(c) {
            continue;
        }

        legal_moves.push(m);
        b.unapply_last_move();
    }

    return legal_moves
}
