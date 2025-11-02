//! FIXME: castling

use super::{Board, Piece, MoveList, Move, MoveFlags};

pub fn generate_king_pseudolegals(b: &Board, for_piece_at_index: u8, original_piece: &Piece) -> MoveList {
    let mut moves: MoveList = MoveList::new();
    let mut checking: isize;  // bad idea..

    for movemement in [super::DOWN_LEFT_DIR, super::DOWN_RIGHT_DIR, super::UP_LEFT_DIR, super::UP_RIGHT_DIR, super::ONE_FILE_LEFT, super::ONE_FILE_RIGHT, super::ONE_RANK_DOWN, super::ONE_RANK_UP] {
        checking = for_piece_at_index as isize;
        checking += movemement;

        // ensure we're not past the edge of the board, as that would be bad
        if checking < 0 || checking >= 64 { 
            continue; 
        }

        if let Some(p) = b.pieces[checking as usize] {
            // if it's a friendly piece we just ignore it and continue
            if p.colour == original_piece.colour {
                continue;
            }

            // otherwise we can capture or move to an empty square
        }

        moves.push(Move {
            from: for_piece_at_index,
            to: checking as u8,
            promotion: None,
            flags: MoveFlags::empty()
        });
    }

    return moves
}
