#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Game {
    board: Board,
    color: Color,
    castling_rights: CastlingRights,
    en_passant_square: EnPassant,
    halfmove_clock: usize,
    fullmove_clock: usize,
}

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "{}\n{}\n{}\n{}\n{} moves to draw by 50 move rule\nAt turn {}",
            self.board,
            self.color,
            self.castling_rights,
            self.en_passant_square,
            50 - self.halfmove_clock,
            self.fullmove_clock
        )
    }
}

impl Game {
    pub fn from_fen(fen: &str) -> Option<Self> {
        let fen = fen.split_whitespace().collect::<Vec<_>>();
        if fen.len() != 6 {
            eprintln!("Fen string has 6 segments, found {}", fen.len());
            return None;
        }
        Some(Self {
            board: Board::from_fen(fen[0])?,
            color: Color::from_char(fen[1].chars().next()?)?,
            castling_rights: CastlingRights::from_fen(fen[2]),
            en_passant_square: EnPassant(BoardIndex::from_fen(fen[3])),
            halfmove_clock: fen[4].parse().ok()?,
            fullmove_clock: fen[5].parse().ok()?,
        })
    }

    pub fn to_fen(&self) -> String {
        format!(
            "{} {} {} {} {} {}",
            self.board.to_fen(),
            self.color.to_fen(),
            self.castling_rights.to_fen(),
            if let Some(en) = self.en_passant_square.0 {
                en.to_fen()
            } else {
                "-".to_string()
            },
            self.halfmove_clock,
            self.fullmove_clock,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Board([[Square; 8]; 8]);

use std::fmt;

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (rank, row) in self.0.iter().enumerate() {
            write!(f, "{} ", 8 - rank)?;

            for square in row {
                let c = match square {
                    Square::Empty => '.',
                    Square::Occupied(piece) => piece.to_fen(),
                };
                write!(f, "{} ", c)?;
            }

            writeln!(f)?;
        }

        writeln!(f, "  a b c d e f g h")
    }
}
impl Board {
    fn from_fen(fen: &str) -> Option<Self> {
        let temp = fen
            .split('/')
            .map(|row| {
                let mut tmp = [Square::Empty; 8];
                let mut i = 0;
                for sq in row.chars().map(|c| {
                    Some((
                        c.to_digit(9),
                        match Piece::from_char(c) {
                            Some(p) => Square::Occupied(p),
                            None => {
                                if c.is_digit(9) && c != '0' {
                                    Square::Empty
                                } else {
                                    eprintln!("Unrecoganized piece identifier: {c}");
                                    return None;
                                }
                            }
                        },
                    ))
                }) {
                    if let Some(sq) = sq {
                        if let Some(skip) = sq.0 {
                            i += skip as usize;
                            if i > 8 {
                                return None;
                            }
                        } else {
                            if i >= 8 {
                                return None;
                            }
                            tmp[i] = sq.1;
                            i += 1;
                        }
                    } else {
                        return None;
                    }
                }
                Some(tmp)
            })
            .collect::<Vec<_>>();
        if temp.len() != 8 {
            eprintln!("Board should have 8 rows found: {}", temp.len());
            return None;
        }

        let mut out = [[Square::Empty; 8]; 8];

        for i in 0..8 {
            out[i] = temp[i]?;
        }

        Some(Board(out))
    }
    pub fn to_fen(&self) -> String {
        let mut fen = String::new();

        for (rank_idx, rank) in self.0.iter().enumerate() {
            let mut empty = 0;

            for square in rank {
                match square {
                    Square::Empty => empty += 1,
                    Square::Occupied(piece) => {
                        if empty > 0 {
                            fen.push(char::from_digit(empty, 10).unwrap());
                            empty = 0;
                        }
                        fen.push(piece.to_fen());
                    }
                }
            }

            if empty > 0 {
                fen.push(char::from_digit(empty, 10).unwrap());
            }

            if rank_idx != 7 {
                fen.push('/');
            }
        }

        fen
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EnPassant(pub Option<BoardIndex>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BoardIndex(usize, usize);

impl fmt::Display for EnPassant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(s) = self.0 {
            writeln!(f, "En passant active at {}", &s.to_fen())
        } else {
            writeln!(f, "No en passant active")
        }
    }
}

impl fmt::Display for BoardIndex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", &self.to_fen())
    }
}
impl BoardIndex {
    fn from_fen(fen: &str) -> Option<Self> {
        if fen.len() != 2 {
            eprintln!("Index length found: {}, should be 2", fen.len());
            return None;
        }
        fen.chars()
            .collect::<Vec<_>>()
            .windows(2)
            .map(|x| {
                Some(Self(
                    x[0].to_digit(18)? as usize - 10,
                    x[1].to_digit(10)? as usize - 1,
                ))
            })
            .next()
            .flatten()
    }
    pub fn to_fen(&self) -> String {
        [
            char::from_digit(self.0 as u32 + 10, 18).unwrap(),
            char::from_digit(self.1 as u32 + 1, 10).unwrap(),
        ]
        .iter()
        .collect()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Square {
    Empty,
    Occupied(Piece),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Piece {
    class: Class,
    color: Color,
}

impl Piece {
    fn from_char(fen: char) -> Option<Self> {
        Some(Self {
            class: Class::from_char(fen)?,
            color: Color::from_bool(fen.is_ascii_uppercase()),
        })
    }
    pub fn to_fen(&self) -> char {
        if self.color == Color::Light {
            self.class.to_fen().to_ascii_uppercase()
        } else {
            self.class.to_fen().to_ascii_lowercase()
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Pawn,
    Bishop,
    Knight,
    Rook,
    Queen,
    King,
}

impl Class {
    fn from_char(fen: char) -> Option<Self> {
        match fen.to_ascii_lowercase() {
            'p' => Some(Self::Pawn),
            'b' => Some(Self::Bishop),
            'n' => Some(Self::Knight),
            'r' => Some(Self::Rook),
            'q' => Some(Self::Queen),
            'k' => Some(Self::King),
            _ => None,
        }
    }
    pub fn to_fen(&self) -> char {
        match self {
            Class::Pawn => 'p',
            Class::Bishop => 'b',
            Class::Knight => 'n',
            Class::Rook => 'r',
            Class::Queen => 'q',
            Class::King => 'k',
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Color {
    Light,
    Dark,
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "{}",
            match *self {
                Color::Light => "Light pieces to move",
                Color::Dark => "Dark pieces to move",
            }
        )
    }
}
impl Color {
    fn from_char(fen: char) -> Option<Self> {
        match fen {
            'w' => Some(Color::Light),
            'b' => Some(Color::Dark),
            _ => None,
        }
    }

    fn from_bool(fen: bool) -> Self {
        match fen {
            true => Color::Light,
            false => Color::Dark,
        }
    }
    pub fn to_fen(&self) -> &str {
        match self {
            Color::Light => "w",
            Color::Dark => "b",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CastlingRights {
    light_king_side: bool,
    light_queen_side: bool,
    dark_king_side: bool,
    dark_queen_side: bool,
}

impl CastlingRights {
    fn from_fen(fen: &str) -> Self {
        Self {
            light_king_side: fen.contains('K'),
            light_queen_side: fen.contains('Q'),
            dark_king_side: fen.contains('k'),
            dark_queen_side: fen.contains('q'),
        }
    }
    pub fn to_fen(&self) -> String {
        let lk = if self.light_king_side { 'K' } else { ' ' };
        let lq = if self.light_queen_side { 'Q' } else { ' ' };
        let dk = if self.dark_king_side { 'k' } else { ' ' };
        let dq = if self.dark_queen_side { 'q' } else { ' ' };
        let tmp = [lk, lq, dk, dq];
        let tmp = tmp
            .iter()
            .filter(|c| !c.is_ascii_whitespace())
            .collect::<String>();
        if tmp.is_empty() {
            "-".to_string()
        } else {
            tmp
        }
    }
}

impl fmt::Display for CastlingRights {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", &self.to_fen())
    }
}
