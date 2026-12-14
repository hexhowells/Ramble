use bitvec::prelude::*;
use rand::seq::IndexedRandom;
use crate::trie::Trie;


type BitField = BitArr!(for 100, in u64, Lsb0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Multiplier {
    Normal,
    DoubleLetter,
    TripleLetter,
    DoubleWord,
    TripleWord,
}


enum Direction {
    Vertical,
    Horizontal,
}


const N: Multiplier = Multiplier::Normal;
const DL: Multiplier = Multiplier::DoubleLetter;
const TL: Multiplier = Multiplier::TripleLetter;
const DW: Multiplier = Multiplier::DoubleWord;
const TW: Multiplier = Multiplier::TripleWord;

const EMPTY: u8 = 27;
const BLANK: usize = 225;


pub const BOARD_MULTIPLIERS: [Multiplier; 225] = [
    TW, N,  N,  DL, N,  N,  N,  TW, N,  N,  N,  DL, N,  N,  TW,
    N,  DW, N,  N,  N,  TL, N,  N,  N,  TL, N,  N,  N,  DW, N, 
    N,  N,  DW, N,  N,  N,  DL, N,  DL, N,  N,  N,  DW, N,  N, 
    DL, N,  N,  DW, N,  N,  N,  DL, N,  N,  N,  DW, N,  N,  DL,
    N,  N,  N,  N,  DW, N,  N,  N,  N,  N,  DW, N,  N,  N,  N, 
    N,  TL, N,  N,  N,  TL, N,  N,  N,  TL, N,  N,  N,  TL, N, 
    N,  N,  DL, N,  N,  N,  DL, N,  DL, N,  N,  N,  DL, N,  N, 
    TW, N,  N,  DL, N,  N,  N,  DW, N,  N,  N,  DL, N,  N,  TW,
    N,  N,  DL, N,  N,  N,  DL, N,  DL, N,  N,  N,  DL, N,  N, 
    N,  TL, N,  N,  N,  TL, N,  N,  N,  TL, N,  N,  N,  TL, N, 
    N,  N,  N,  N,  DW, N,  N,  N,  N,  N,  DW, N,  N,  N,  N, 
    DL, N,  N,  DW, N,  N,  N,  DL, N,  N,  N,  DW, N,  N,  DL,
    N,  N,  DW, N,  N,  N,  DL, N,  DL, N,  N,  N,  DW, N,  N, 
    N,  DW, N,  N,  N,  TL, N,  N,  N,  TL, N,  N,  N,  DW, N, 
    TW, N,  N,  DL, N,  N,  N,  TW, N,  N,  N,  DL, N,  N,  TW,
];

// TILE_SCORES[(char as u8 - b'A') as usize]
pub const TILE_SCORES: [u8; 27] = [
    1,  // A
    3,  // B
    3,  // C
    2,  // D
    1,  // E
    4,  // F
    2,  // G
    4,  // H
    1,  // I
    8,  // J
    5,  // K
    1,  // L
    3,  // M
    1,  // N
    1,  // O
    3,  // P
    10, // Q
    1,  // R
    1,  // S
    1,  // T
    1,  // U
    4,  // V
    4,  // W
    8,  // X
    4,  // Y
    10, // Z
    0,  // [Blank]
];

pub const TILE_MAP: [u8; 100] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0,          // A (9)
    1, 1,                               // B (2)
    2, 2,                               // C (2)
    3, 3, 3, 3,                         // D (4)
    4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, // E (12)
    5, 5,                               // F (2)
    6, 6, 6,                            // G (3)
    7, 7,                               // H (2)
    8, 8, 8, 8, 8, 8, 8, 8, 8,          // I (9)
    9,                                  // J (1)
    10,                                 // K (1)
    11, 11, 11, 11,                     // L (4)
    12, 12,                             // M (2)
    13, 13, 13, 13, 13, 13,             // N (6)
    14, 14, 14, 14, 14, 14, 14, 14,     // O (8)
    15, 15,                             // P (2)
    16,                                 // Q (1)
    17, 17, 17, 17, 17, 17,             // R (6)
    18, 18, 18, 18,                     // S (4)
    19, 19, 19, 19, 19, 19,             // T (6)
    20, 20, 20, 20,                     // U (4)
    21, 21,                             // V (2)
    22, 22,                             // W (2)
    23,                                 // X (1)
    24, 24,                             // Y (2)
    25,                                 // Z (1)
    26, 26                              // Blank (2)
];

pub const LETTER_TILE_INDEX: [usize; 26] = [
    0,  // A
    9,  // B
    11, // C
    13, // D
    17, // E
    29, // F
    31, // G
    34, // H
    36, // I
    45, // J
    46, // K
    47, // L
    51, // M
    53, // N
    59, // O
    67, // P
    69, // Q
    70, // R
    76, // S
    80, // T
    86, // U
    90, // V
    92, // W
    94, // X
    95, // Y
    97, // Z
];


#[derive(Debug)]
struct Move {
    play_tiles: BitField,
    pos_tiles: Vec<(usize, usize)>,
    blank_tiles: [usize; 2]
}


pub struct Board {
    board: [u8; 225],
    blank_tiles: [usize; 2],
    pub scores: [u16; 2],
    bag: BitField,
    pub racks: [BitField; 2],
    first_turn: bool,
    dictionary: Trie,
}


impl Board {
    pub fn new(dict: Trie) -> Self {
        Self {
            board: [EMPTY; 225],
            blank_tiles: [BLANK; 2],
            scores: [0; 2],
            bag: bitarr![u64, Lsb0; 1; 100],
            racks: [bitarr![u64, Lsb0; 0; 100]; 2],
            first_turn: true,
            dictionary: dict
        }
    }


    pub fn state(&self) {
        println!("\n    A B C D E F G H I J K L M N O");
        println!("  +-------------------------------+");
        for (i, row) in self.board.chunks(15).enumerate() {
            let row_str: String = row.iter()
                .map(|&x| match x {
                    EMPTY => '.',
                    26 => '*',
                    _ => (x + b'A') as char,
                })
                .flat_map(|c| vec![' ', c])
                .collect();
            println!("{:2}|{}", i + 1, row_str);
        }
        println!("  +-------------------------------+\n");
        
        for p in 0..2 {
            let mut rack_str = String::new();
            for idx in 0..100 {
                if self.racks[p][idx] {
                    let val = TILE_MAP[idx];
                    let ch = if val == 26 { '*' } else { (val + b'A') as char };
                    rack_str.push(ch);
                    rack_str.push(' ');
                }
            }
            println!("[P{}] Score: {} | Rack: {}", p + 1, self.scores[p], rack_str.trim_end());
        }
    }


    pub fn draw(&mut self, n: usize, player: usize) {
        let set_indices: Vec<usize> = (0..100)
            .filter(|&idx| self.bag[idx])
            .collect();

        let move_count = n.min(set_indices.len());
        let mut rng = rand::rng();

        for &idx in set_indices.sample(&mut rng, move_count) {
            self.bag.set(idx, false);
            self.racks[player].set(idx, true);
        }
    }


    pub fn exchange(&mut self, player: usize, exchange_tiles: BitField) -> Result<(), &'static str> {
        if self.racks[player] & exchange_tiles == exchange_tiles {
            self.draw(exchange_tiles.count_ones(), player);
            self.racks[player] ^= exchange_tiles;
            self.bag |= exchange_tiles;

            Ok(())
        } else {
            Err("Invalid exchange mask")
        }
    }


    fn compute_score(&self, word_positions: &Vec<Vec<usize>>, play_tiles: BitField) -> u16 {
        let mut score: u16 = 0;

        if play_tiles.count_ones() == 7 {
            score = 50;
        }
        
        for word_pos in word_positions {
            let mut word_score: u16 = 0;
            let mut word_mul = 1;

            for tile_pos in word_pos {
                if self.blank_tiles.contains(tile_pos) {
                   continue; 
                }

                let mut letter_score: u16 = TILE_SCORES[self.board[*tile_pos] as usize].into();

                match BOARD_MULTIPLIERS[*tile_pos] {
                    N => {},
                    DL => letter_score *= 2,
                    TL => letter_score *= 3,
                    DW => word_mul *= 2,
                    TW => word_mul *= 3,
                }

                word_score += letter_score;
            }

            score += word_score * word_mul;
        }

        score
    }


    pub fn play(&mut self, player: usize, play_tiles: BitField, pos_tiles: &[(usize, usize)], blank_tiles: &[usize; 2]) -> Result<(), &'static str> {
        if self.racks[player] & play_tiles == play_tiles {
            let board_copy = self.board;

            for &(tile_pos, tile_idx) in pos_tiles.iter() {
                let tile_val = TILE_MAP[tile_idx];
                self.board[tile_pos] = tile_val;
            }

            match self.validate(pos_tiles) {
                Ok(words_pos) => {
                    self.racks[player] ^= play_tiles;

                    for i in 0..2 {
                        if blank_tiles[i] != BLANK {
                            if self.blank_tiles[i] != BLANK {
                                return Err("Blank tile already used");
                            }
                            self.blank_tiles[i] = blank_tiles[i];
                        }
                    }
                    
                    let score = self.compute_score(&words_pos, play_tiles);
                    self.scores[player] += score as u16;
                    
                    self.first_turn = false;
                    
                    Ok(())
                }
                Err(err) => {
                    self.board = board_copy;
                    Err(err)
                }
            }
        } else {
            Err("Invalid play mask")
        }
    }


    fn scan_word(&self, mut tile_pos: usize, direc: Direction) -> (Vec<u8>, Vec<usize>) {
        let mut word: Vec<u8> = Vec::new();
        let mut word_pos: Vec<usize> = Vec::new();
        
        match direc {
            Direction::Horizontal => {
                while tile_pos % 15 != 0 && self.board[tile_pos-1] != EMPTY {
                    tile_pos -= 1;
                }

                loop {
                    word.push(self.board[tile_pos]);
                    word_pos.push(tile_pos);
                    tile_pos += 1;
                    if tile_pos % 15 == 0 || self.board[tile_pos] == EMPTY {
                        break;
                    }
                }
            }

            Direction::Vertical => {
                while tile_pos > 14 && self.board[tile_pos-15] != EMPTY {
                    tile_pos -= 15;
                }

                loop {
                    word.push(self.board[tile_pos]);
                    word_pos.push(tile_pos);
                    tile_pos += 15;
                    if tile_pos >= 225 || self.board[tile_pos] == EMPTY {
                        break;
                    }
                }
            }
        }

        (word, word_pos)
    }


    fn all_words_valid(&self, words: &Vec<Vec<u8>>) -> bool {
        words.iter().all(|word| self.dictionary.contains(word))
    }


    fn get_all_new_words(&self, pos_tiles: &[(usize, usize)], mut start_pos: usize, same_row: bool) -> (Vec<Vec<u8>>, Vec<Vec<usize>>) {
        let mut words: Vec<Vec<u8>> = Vec::new();
        let mut words_pos: Vec<Vec<usize>> = Vec::new();
        let mut word: Vec<u8> = Vec::new();
        let mut word_pos: Vec<usize> = Vec::new();

        if same_row {
            while start_pos % 15 != 0 && self.board[start_pos-1] != EMPTY {
                start_pos -= 1;
            }

            loop {
                word.push(self.board[start_pos]);
                word_pos.push(start_pos);
                if (start_pos >= 15 && self.board[start_pos-15] != EMPTY) || (start_pos < 210 && self.board[start_pos+15] != EMPTY) {
                    if pos_tiles.iter().any(|&(pos, _)| pos == start_pos) {
                        let (adj_word, adj_word_pos) = self.scan_word(start_pos, Direction::Vertical);
                        words.push(adj_word);
                        words_pos.push(adj_word_pos);
                    }
                }
                start_pos += 1;
                if start_pos % 15 == 0 || self.board[start_pos] == EMPTY {
                    break;
                }
            }
        } else {
            while start_pos > 14 && self.board[start_pos-15] != EMPTY {
                start_pos -= 15;
            }

            loop {
                word.push(self.board[start_pos]);
                word_pos.push(start_pos);
                if (start_pos % 15 != 0 && self.board[start_pos-1] != EMPTY) || (start_pos % 15 != 14 && self.board[start_pos+1] != EMPTY) {
                    if pos_tiles.iter().any(|&(pos, _)| pos == start_pos) {
                        let (adj_word, adj_word_pos) = self.scan_word(start_pos, Direction::Horizontal);
                        words.push(adj_word);
                        words_pos.push(adj_word_pos);
                    }
                }
                start_pos += 15;
                if start_pos >= 225 || self.board[start_pos] == EMPTY {
                    break;
                }
            }
        }

        if word.len() > 1 {
            words.push(word);
            words_pos.push(word_pos);
        }

        (words, words_pos)
    }


    fn validate(&self, pos_tiles: &[(usize, usize)]) -> Result<Vec<Vec<usize>>, &'static str> {
        if self.first_turn == true && self.board[112] == EMPTY {
            return Err("First move not played in the center!");
        }

        if pos_tiles.is_empty() {
            return Err("No tiles played!");
        }

        let first_pos = pos_tiles[0].0;
        let target_row = first_pos / 15;
        let target_col = first_pos % 15;

        let same_row = pos_tiles.iter().all(|&(pos, _)| pos / 15 == target_row);
        let same_col = pos_tiles.iter().all(|&(pos, _)| pos % 15 == target_col);

        if !same_row && !same_col {
            return Err("Tiles are not played in a line!");
        }

        let start_pos = pos_tiles.iter().map(|&(p, _)| p).min().unwrap();
        let end_pos = pos_tiles.iter().map(|&(p, _)| p).max().unwrap();
        let step = if same_row {1} else {15};

        if (start_pos..end_pos).step_by(step).any(|p| self.board[p] == EMPTY) {
            return Err("There are blank tiles between the tiles played!");
        }

        let (words, words_pos) = self.get_all_new_words(pos_tiles, start_pos, same_row);

        if words.is_empty() {
            return Err("Move must form at least one word of 2 or more letters!");
        }

        if !self.all_words_valid(&words) {
            return Err("Not all words are valid!");
        }

        let is_connected = pos_tiles.iter().any(|&(pos, _)| {
            (pos >= 15 && self.board[pos-15] != EMPTY && pos_tiles.iter().all(|&(p, _)| p != pos-15)) ||
            (pos < 210 && self.board[pos+15] != EMPTY && pos_tiles.iter().all(|&(p, _)| p != pos+15)) ||
            (pos % 15 != 0 && self.board[pos-1] != EMPTY && pos_tiles.iter().all(|&(p, _)| p != pos-1)) ||
            (pos % 15 != 14 && self.board[pos+1] != EMPTY && pos_tiles.iter().all(|&(p, _)| p != pos+1))
        });

        if !self.first_turn && !is_connected {
            return Err("Tiles are not connected to graph!");
        }

        Ok(words_pos)
    }


    fn get_start_pos(&self, location: &str) -> Result<(bool, usize, usize), &'static str> {
        let mut chars = location.chars().peekable();
        if chars.peek().is_none() { 
            return Err("Empty location"); 
        }

        let is_vertical: bool;
        let row: usize;
        let col: usize;

        let first = *chars.peek().unwrap();
        
        if first.is_ascii_alphabetic() {
            is_vertical = true;
            col = (first.to_ascii_uppercase() as u8 - b'A') as usize;
            
            chars.next(); 
            let num_str: String = chars.collect();
            row = num_str.parse::<usize>().map_err(|_| "Invalid row")? - 1;
        } else if first.is_ascii_digit() {
            is_vertical = false;
            let mut num_str = String::new();
            
            while let Some(&c) = chars.peek() {
                if c.is_ascii_digit() {
                    num_str.push(c);
                    chars.next();
                } else {
                    break;
                }
            }
            row = num_str.parse::<usize>().map_err(|_| "Invalid row")? - 1;
            let letter = chars.next().ok_or("Missing col")?;
            col = (letter.to_ascii_uppercase() as u8 - b'A') as usize;
        } else {
            return Err("Invalid location format");
        }

        return Ok((is_vertical, row, col));
    }


    pub fn get_tile_index(&self, player: usize, tile: char, exclude: &BitArr!(for 100, in u64, Lsb0)) -> Result<usize, &'static str> {
        let letter_val = match tile {
            'A'..='Z' | 'a'..='z' => tile.to_ascii_uppercase() as u8 - b'A',
            '*' => 26,
            _ => return Err("Invalid tile character."),
        };

        let available = self.racks[player] & !*exclude;

        available
            .iter_ones()
            .find(|&idx| TILE_MAP[idx] == letter_val)
            .ok_or("Tile not found in rack")
    }


    fn search_for_words(
        &self, 
        pos: usize, 
        incr: usize, 
        node: usize, 
        rack: BitField, 
        play_tiles: BitField, 
        pos_tiles: &mut Vec<(usize, usize)>, 
        blank_tiles: [usize; 2], 
        results: &mut Vec<Move>
    ) {
        let has_next = (incr == 1 && pos % 15 < 14) || (incr == 15 && pos < 210);

        if self.board[pos] == EMPTY {
            let mut seen: u32 = 0;
            
            for tile_idx in rack.iter_ones() {
                let letter = TILE_MAP[tile_idx];
                if letter == 26 {  // blank tile
                    let mut next_play = play_tiles;
                    next_play.set(tile_idx, true);
                    let mut next_rack = rack;
                    next_rack.set(tile_idx, false);
                    let mut next_blanks = blank_tiles;
                    next_blanks[tile_idx - 98] = pos;

                    for sub_letter in 0..26u8 {
                        if let Some((next_node, is_end)) = self.dictionary.step(node, sub_letter) {
                            pos_tiles.push((pos, LETTER_TILE_INDEX[sub_letter as usize]));
                            if is_end && (!has_next || self.board[pos + incr] == EMPTY) {
                                results.push(Move{
                                    play_tiles: next_play, 
                                    pos_tiles: pos_tiles.clone(), 
                                    blank_tiles: next_blanks
                                });
                            }

                            if has_next {
                                self.search_for_words(pos+incr, incr, next_node, next_rack, next_play, pos_tiles, next_blanks, results);
                            }

                            pos_tiles.pop();
                        }
                    }
                    continue;
                }
                if seen & (1 << letter) != 0 {
                    continue;
                }
                seen |= 1 << letter;

                if let Some((next_node, is_end)) = self.dictionary.step(node, letter) {
                    // track played tile
                    let mut next_play = play_tiles;
                    next_play.set(tile_idx, true);
                    
                    // remove played tile from rack
                    let mut next_rack = rack;
                    next_rack.set(tile_idx, false);
                    
                    // track tile position on board
                    pos_tiles.push((pos, tile_idx));
                    
                    if is_end && (!has_next || self.board[pos + incr] == EMPTY) {
                        results.push(Move{play_tiles: next_play, pos_tiles: pos_tiles.clone(), blank_tiles: blank_tiles});
                    }

                    // prevent walking off the board
                    if has_next {
                        self.search_for_words(pos+incr, incr, next_node, next_rack, next_play, pos_tiles, blank_tiles, results);
                    }
                    pos_tiles.pop();
                }
            }
        } else {
            let letter = self.board[pos];
            if let Some((next_node, is_end)) = self.dictionary.step(node, letter) {
                if is_end && !pos_tiles.is_empty() && (!has_next || self.board[pos + incr] == EMPTY) {
                    results.push(Move{play_tiles: play_tiles, pos_tiles: pos_tiles.clone(), blank_tiles: blank_tiles});
                }
                
                // prevent walking off the board
                if has_next {
                    self.search_for_words(pos+incr, incr, next_node, rack, play_tiles, pos_tiles, blank_tiles, results);
                }
            }
        }
    }


    pub fn get_possible_words(&mut self, player: usize) {
        let mut results: Vec<Move> = Vec::new();
        let mut pos_tiles = Vec::with_capacity(25);

        for start_pos in 0..self.board.len() {
            for incr in [1, 15] {
                let at_edge = (incr == 1 && start_pos % 15 == 0) || (incr == 15 && start_pos < 15);
                if start_pos+incr < 225 && (at_edge || self.board[start_pos-incr] == EMPTY) {
                    self.search_for_words(start_pos, incr, 0, self.racks[player], BitField::ZERO, &mut pos_tiles, [BLANK; 2], &mut results);
                }
            }
        }

        let mut valid_moves: Vec<(u16, Move)> = Vec::new();
        for result in results {
            let board_copy = self.board;

            for &(tile_pos, tile_idx) in result.pos_tiles.iter() {
                let tile_val = TILE_MAP[tile_idx];
                self.board[tile_pos] = tile_val;
            }

            if let Ok(words_pos) = self.validate(&result.pos_tiles) {
                let score = self.compute_score(&words_pos, result.play_tiles);
                valid_moves.push((score, result));
            }

            self.board = board_copy;
        }

        if let Some((_, best_move)) = valid_moves.into_iter().max_by_key(|(k, _)| *k) {
            self.play(player, best_move.play_tiles, &best_move.pos_tiles, &best_move.blank_tiles).expect("Searched word cannot be played!");
            self.draw(7 - self.racks[player].count_ones(), player);
        }
    } 


    pub fn play_notation(&mut self, player: usize, location: &str, word: &str) -> Result<(), &'static str> {
        let (is_vertical, row, col) = self.get_start_pos(location)?;

        if row > 14 || col > 14 { 
            return Err("Location out of bounds"); 
        }

        let mut current_pos = row * 15 + col;
        let step = if is_vertical { 15 } else { 1 };
        
        let mut mask = bitarr![u64, Lsb0; 0; 100];
        let mut pos_tiles = Vec::new();
        let rack = self.racks[player];

        let mut blank_tiles = [BLANK; 2];
        let mut next_tile_blank = false;

        for ch in word.to_ascii_uppercase().chars() {
            if current_pos >= 225 || (!is_vertical && current_pos / 15 != row) {
                return Err("Word exceeds board boundaries");
            }

            if ch == '*' {
                next_tile_blank = true;
                continue;
            }

            let letter_val = ch as u8 - b'A';
            
            if self.board[current_pos] != EMPTY {
                if self.board[current_pos] != letter_val {
                    return Err("Word conflicts with existing tiles on board");
                }
            } else {
                if next_tile_blank {
                    if rack[98] && blank_tiles[0] == BLANK {
                        blank_tiles[0] = current_pos;
                        mask.set(98, true);
                    } else if  rack[99] && blank_tiles[1] == BLANK {
                        mask.set(99, true);
                        blank_tiles[1] = current_pos;
                    } else {
                        return Err("Blank tile in use or not found in rack");
                    }
                }

                let mut found = false;
                for idx in 0..100 {
                    if (rack[idx] || next_tile_blank) && !mask[idx] && TILE_MAP[idx] == letter_val {
                        if !next_tile_blank {
                            mask.set(idx, true);
                        }
                        pos_tiles.push((current_pos, idx));
                        found = true;
                        break;
                    }
                }

                next_tile_blank = false;
                
                if !found {
                    return Err("Required tile not found in rack");
                }
            }
            current_pos += step;
        }

        self.play(player, mask, &pos_tiles, &blank_tiles)
    }
}
