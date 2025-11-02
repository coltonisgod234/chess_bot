use std::{fmt::{Display, Error, Write}, ops::Not};

use bitflags::bitflags;

pub mod movegen;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceType {
    King,
    Queen,
    Bishop,
    Rook,
    Knight,
    Pawn,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Colour {
    White = 0,
    Black = 1,
}

impl Not for Colour {
    type Output = Colour;
    fn not(self) -> Self::Output {
        return match self {
            Self::White => Self::Black,
            Self::Black => Self::White
        }
    }
}

// 
// piece
// 

bitflags! {
    #[derive(Clone, Copy, Debug)]
    pub struct PieceFlags: u8 {
        const PawnCanDoublePush = 0b0000001;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Piece {
    kind: PieceType,
    colour: Colour,
    flags: PieceFlags,
}

impl Display for Piece {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut ch: char = match self.kind {
            PieceType::Bishop => 'b',
            PieceType::King => 'k',
            PieceType::Knight => 'n',
            PieceType::Pawn => 'p',
            PieceType::Queen => 'q',
            PieceType::Rook => 'r',
        };

        if self.colour == Colour::Black {
            ch.make_ascii_uppercase();
        }

        return write!(f, "{}", ch)
    }
}

impl Piece {
    pub fn new(colour: Colour, t: PieceType) -> Self {
        return Self {
            kind: t,
            colour: colour,
            flags: PieceFlags::empty(),
        }
    }
}

// 
// move
// 
bitflags! {
    #[derive(Clone, Copy, Debug)]
    pub struct MoveFlags: u8 {
        const CastleKingside    = 0b0000001;
        const CastleQueenside   = 0b0000010;
        const EnPassant         = 0b0000100;
        const Promotion         = 0b0001000;
        const DoublePush        = 0b0010000;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Move {
    // in the case of a castle, to and from are the king's source and destination squares
    from: u8,
    to: u8,

    promotion: Option<Piece>,
    flags: MoveFlags,
}

//
// board
//

bitflags! {
    #[derive(Clone, Copy, Debug)]
    pub struct BoardFlags: u8 {
        const WhiteQueensideCastle = 0b00000001;
        const BlackQueensideCastle = 0b00000010;
        const WhiteKingsideCastle  = 0b00000100;
        const BlackKingsideCastle  = 0b00001000;
        const BlackToMove          = 0b00010000;
        const BlackInCheck         = 0b00100000;
        const WhiteInCheck         = 0b01000000;
        const RESERVED             = 0b10000000;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct UndoInfo {
    moved_piece: Piece,
    move_made: Move,
    captured_piece: Option<Piece>,
    prev_flags: BoardFlags,
}

const MAX_MOVES: usize = 1024;
#[derive(Debug)]
pub struct Board {
    // dumb way but idgaf
    movestack: [Option<UndoInfo>; MAX_MOVES],
    movestack_top: u16,

    // actual shit
    pub pieces: [Option<Piece>; 64],
    pub num_moves_passed: usize,
    pub flags: BoardFlags,
    pub white_king_square: u8,
    pub black_king_square: u8,
}

fn get_castle_rook_squares(king_from: u8, king_to: u8) -> Option<(usize, usize)> {
    match (king_from, king_to) {
        (4, 6)   => Some((7, 5)),   // White kingside
        (4, 2)   => Some((0, 3)),   // White queenside
        (60, 62) => Some((63, 61)), // Black kingside
        (60, 58) => Some((56, 59)), // Black queenside
        _        => None,
    }
}

impl Board {
    const START_POS: [Option<Piece>; 64] = [
        // rank 1
        Some(Piece { colour: Colour::White, kind: PieceType::Rook, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::White, kind: PieceType::Knight, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::White, kind: PieceType::Bishop, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::White, kind: PieceType::Queen, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::White, kind: PieceType::King, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::White, kind: PieceType::Bishop, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::White, kind: PieceType::Knight, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::White, kind: PieceType::Rook, flags: PieceFlags::empty() }),

        // rank 2
        Some(Piece { colour: Colour::White, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::White, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::White, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::White, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::White, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::White, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::White, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::White, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),

        // ranks 3, 4, 5 and 6
        None, None, None, None, None, None, None, None,
        None, None, None, None, None, None, None, None,
        None, None, None, None, None, None, None, None,
        None, None, None, None, None, None, None, None,

        // rank 7
        Some(Piece { colour: Colour::Black, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Pawn, flags: PieceFlags::PawnCanDoublePush }),

        // rank 8
        Some(Piece { colour: Colour::Black, kind: PieceType::Rook, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Knight, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Bishop, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Queen, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::Black, kind: PieceType::King, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Bishop, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Knight, flags: PieceFlags::empty() }),
        Some(Piece { colour: Colour::Black, kind: PieceType::Rook, flags: PieceFlags::empty() }),
    ];

    pub fn startpos() -> Self {
        return Self {
            movestack: [None; MAX_MOVES],
            movestack_top: 0,
            pieces: Self::START_POS,
            flags: BoardFlags::empty(),
            num_moves_passed: 0,
            white_king_square: 3,
            black_king_square: 60
        }
    }

    #[inline(always)]
    pub fn king_square(&self, c: Colour) -> u8 {
        return match c {
            Colour::Black => self.black_king_square,
            Colour::White => self.white_king_square
        }
    }

    pub fn is_in_check(&self, c: Colour) -> bool {
        let moves = movegen::generate_pseudolegal_moves(self, !c);  // opposite of c, as `Colour` implements it that way
        let king_square = self.king_square(c);

        for m in moves {
            if m.to == king_square {
                return true
            }
        }

        return false
    }

    #[inline(always)]
    // FIXME: en passant
    pub fn apply_info(&mut self, m: Move) -> UndoInfo {
        let captured_piece: Option<Piece> = self.pieces[m.to as usize];  // what's being replaced
        let moving_piece: Option<Piece> = self.pieces[m.from as usize].take();  // can't be `None`. If it is, your move/board is invalid YOU FOCKING STOOBID
        self.pieces[m.to as usize] = moving_piece;

        // handle promotions
        if let Some(p) = m.promotion {
            self.pieces[m.to as usize] = Some(p);  // promoted piece goes to 'to'
        }

        // set king square (caching)
        if let Some(maybe_king) = moving_piece {
            if maybe_king.kind == PieceType::King {
                match maybe_king.colour {
                    Colour::White => self.white_king_square = m.to,
                    Colour::Black => self.black_king_square = m.to
                }
            }
        }

        // assume castling is legal here
        // in the case of a castle, `to` and `from` are the king's source and destination squares
        // so, in our castle handling here, we only have to worry about the rook movement.
        if let Some((rook_from, rook_to)) = get_castle_rook_squares(m.from, m.to) {
            let rook_piece = self.pieces[rook_from].take();
            self.pieces[rook_to] = rook_piece;
        }

        // set castling rights
        if m.flags.contains(MoveFlags::CastleQueenside) && !self.flags.contains(BoardFlags::BlackToMove) { self.flags.set(BoardFlags::WhiteQueensideCastle, false) }
        else if m.flags.contains(MoveFlags::CastleKingside) && !self.flags.contains(BoardFlags::BlackToMove) { self.flags.set(BoardFlags::WhiteKingsideCastle, false) }
        else if m.flags.contains(MoveFlags::CastleQueenside) && self.flags.contains(BoardFlags::BlackToMove) { self.flags.set(BoardFlags::BlackQueensideCastle, false) }
        else if m.flags.contains(MoveFlags::CastleKingside) && self.flags.contains(BoardFlags::BlackToMove) { self.flags.set(BoardFlags::BlackKingsideCastle, false) }

        // handle double-pushing
        if m.flags.contains(MoveFlags::DoublePush) {
            self.pieces[m.to as usize].unwrap().flags.remove(PieceFlags::PawnCanDoublePush);
        }

        // return info on how to undo the move
        return UndoInfo {
            moved_piece: moving_piece.unwrap(),  // copy, ehsyone?
            move_made: m,  // copy? idfk?
            captured_piece,  // copy!
            prev_flags: self.flags  // much copy!
        }
    }

    pub fn apply_move(&mut self, m: Move) {
        let undo: UndoInfo = self.apply_info(m);

        // push this move to the stack
        self.movestack[self.movestack_top as usize] = Some(undo);
        self.movestack_top += 1;
    }

    #[inline(always)]
    // FIXME: en passant
    pub fn unapply_info(&mut self, info: UndoInfo) {
        // in this function, `from` is where we are "moving" to
        // and `to` is where we are "moving" from.

        // move backwards and un-capture
        if info.move_made.promotion.is_some() {
            self.pieces[info.move_made.from as usize] = Some(info.moved_piece);  // restore pawn if promoted
        } else {
            self.pieces[info.move_made.from as usize] = self.pieces[info.move_made.to as usize];
        }
        self.pieces[info.move_made.to as usize] = info.captured_piece;

        // undo castling
        if let Some((rook_from, rook_to)) = get_castle_rook_squares(info.move_made.from, info.move_made.to) {
            let rook_piece = self.pieces[rook_to].take().unwrap();
            self.pieces[rook_from] = Some(rook_piece);
        }

        // reset board flags to previous state
        self.flags = info.prev_flags;
    }

    pub fn unapply_last_move(&mut self) {
        // pop this move (leaves garbage on stack, doesn't matter as long as the pointer is correct)
        // colton be ready to move this to the bottom of the fn if it FUCKING DIES
        self.movestack_top -= 1;

        self.unapply_info(self.movestack[self.movestack_top as usize].unwrap());
    }

    /// time complexity: O(n)
    pub fn as_ascii(&self) -> Result<String, Error> {
        let mut s = String::new();
        let mut x: u8 = 0;
        for piece in self.pieces {
            if let Some(p) = piece {
                write!(s, "{} ", p)?;
            } else {
                write!(s, ". ")?;
            }

            if x >= 7 {
                s.push('\n');
                x = 0;
            } else {
                x += 1;
            }
        }

        let new_s: String =
            s
            .lines()
            .rev()
            .collect::<Vec<&str>>()
            .join("\n");

        return Ok(new_s)
    }
}

impl Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return write!(f, "{}", self.as_ascii()?);
    }
}