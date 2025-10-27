use pleco::Board;

pub mod ai;

/* fn main() {
    let mut board = Board::default();
    print_board(&board);

    let mut moves: Vec<ChessMove> = Vec::new();
    while board.status() == BoardStatus::Ongoing {
        let best_move: ChessMove = ai::find_best_move(&board, 6).unwrap();
        moves.push(best_move);
        board = board.make_move_new(best_move);

        // reprint board
        // AI plays white here
        print!("\x1Bc");
        print_board(&board);
        print_moves(&moves);

        #[cfg(feature = "user_plays_black")]
        {
            // read this fuckass
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();

            // write the thing
            let mv = parse_move(&input).expect("expected valid input");

            moves.push(mv);
            board = board.make_move_new(mv);

            // after u do it we do it
            print!("\x1Bc");
            print_board(&board);
            print_moves(&moves);
        }
    }
} */

// UCI server - main module
use std::io::{self, BufRead, Write};

const DEPTH: u32 = 8;
fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut lines = stdin.lock().lines();
    let mut board = Board::start_pos();

    loop {
        let line = match lines.next() {
            Some(Ok(l)) => l,
            Some(Err(_)) => continue,
            None => break,
        };

        let line = line.trim();
        if line == "uci" {
            println!("id name artemis-bot 1.0");
            println!("id author Colton");
            println!("uciok");
            stdout.flush().unwrap();
        }

        else if line == "isready" {
            println!("readyok");
            stdout.flush().unwrap();
        }
        
        else if line.starts_with("position") {
            let mut tokens = line.split_whitespace();
            tokens.next(); // skip "position"
            
            board = match tokens.next() {
                Some("startpos") => Board::default(),
                Some("fen") => {
                    // FEN has 6 fields — grab all of them
                    let fen_fields: Vec<&str> = tokens.by_ref().take(6).collect();
                    let fen = fen_fields.join(" ");
                    Board::from_fen(&fen).expect("invalid FEN")
                },
                Some(x) => panic!("unknown position format: {}", x),
                None => panic!("empty position command"),
            };

            // Check for moves after "moves"
            if let Some(next_token) = tokens.next() {
                if next_token == "moves" {
                    for mv_str in tokens {
                        board.apply_uci_move(mv_str);
                    }
                }
            }
        }
        
        else if line.starts_with("go") {
            // compute the best move
            let bestmove = ai::find_best_move_sync(&mut board, DEPTH).expect("no best move.");
            board.apply_move(bestmove);
            println!("bestmove {}", bestmove);
            stdout.flush().unwrap();
        }
        
        else if line == "quit" {
            break;
        }
        
        else {
            println!("info string Unknown command: {}", line);
            stdout.flush().unwrap();
        }
    }
}