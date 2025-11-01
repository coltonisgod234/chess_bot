use crate::chesslib::{PieceFlags, PieceType};

use super::{Board, Piece, MoveList, Move, MoveFlags, is_on_8th_rank, Colour};

pub fn gen_pawn_moves(b: &Board, for_piece_at_index: u8, piece: &Piece) -> MoveList {
    let promotion: bool = is_on_8th_rank(for_piece_at_index as usize);
    if promotion {
        let mut moves: MoveList = MoveList::new();
        for valid_promotion in [PieceType::Queen, PieceType::Rook, PieceType::Bishop, PieceType::Knight] {
            moves.extend(
                pawn_moves(
                    b,
                    for_piece_at_index,
                    piece,
                    Some(Piece::new(piece.colour, valid_promotion))
                )
            );
        }
        return moves
    }

    else {
        return pawn_moves(b, for_piece_at_index, piece, None)
    }
}

// @generated signiture by VS-Code (so it's bad)
// works for both white and black (selects based on `piece`'s colour)
#[inline(always)]
fn pawn_moves(b: &Board, start: u8, piece: &Piece, promotion: Option<Piece>) -> MoveList {
    let mut moves: MoveList = MoveList::new();
    let mut checking: isize = start as isize;

    // top-left
    checking += match piece.colour {
        Colour::White => super::UP_LEFT_DIR,
        Colour::Black => super::DOWN_LEFT_DIR,
    };
    if let Some(p) = b.pieces[checking as usize] {
        // enemy piece (capture)
        if piece.colour != p.colour {
            moves.push(Move {
                from: start,
                to: checking as u8,
                promotion,
                flags: MoveFlags::empty()
            });
        }

        // otherwise it's friendly and we can't make this move
    }
        
    checking = start as isize;
    checking += match piece.colour {
        Colour::White => super::UP_RIGHT_DIR,
        Colour::Black => super::DOWN_RIGHT_DIR,
    };
    // top-right
    if let Some(p) = b.pieces[checking as usize] {
        // enemy piece (capture)
        if piece.colour != p.colour {
            moves.push(Move {
                from: start,
                to: checking as u8,
                promotion,
                flags: MoveFlags::empty()
            });
        }
    }

    // straight upwards
    checking = start as isize;
    checking += match piece.colour {
        Colour::White => super::ONE_RANK_UP,
        Colour::Black => super::ONE_RANK_DOWN,
    };
    if let None = b.pieces[checking as usize] {
        moves.push(Move {
            from: start,
            to: checking as u8,
            promotion: None,
            flags: MoveFlags::empty()
        });

        if piece.flags.contains(PieceFlags::PawnCanDoublePush) {
            checking += match piece.colour {
                Colour::White => super::ONE_RANK_UP,
                Colour::Black => super::ONE_RANK_DOWN,
            };
            moves.push(Move {
                from: start,
                to: checking as u8,
                promotion: None,
                flags: MoveFlags::DoublePush  // be sure to indicate this is a double push
            });
        }
    }

    return moves
}
