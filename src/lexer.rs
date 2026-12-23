// ==================================================================================
// ABSTRACT RESOLVER
// Copyright (c) 2026 Marcus Pratt / Fulminix Systems. All Rights Reserved.
// Licensed under the GNU Affero General Public License v3 (AGPLv3).
// For commercial inquiries, contact the author directly.
// ==================================================================================
// lexer.rs
use std::ops::Range;

/// Minimal variants tracking only structural anchors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Open,       // Represents structures starting like '{', '[', or '('
    Close,      // Represents structures ending like '}', ']', or ')'
    Identifier, // Represents continuous alphanumeric text blocks/names to count as units
    Terminal,   // Represents semicolons or explicit statement-end markers
}

/// Pairs a TokenType with an exact, non-allocating absolute byte span in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub token_type: TokenType,
    pub span: Range<usize>,
}

#[inline]
fn is_word_boundary(bytes: &[u8], pos: usize, kw: &[u8]) -> bool {
    if !bytes[pos..].starts_with(kw) {
        return false;
    }
    let left_clear = pos == 0 || !(bytes[pos - 1].is_ascii_alphanumeric() || bytes[pos - 1] == b'_');
    let right_idx = pos + kw.len();
    let right_clear = right_idx >= bytes.len() || !(bytes[right_idx].is_ascii_alphanumeric() || bytes[right_idx] == b'_');
    left_clear && right_clear
}

/// Scans raw character bytes linearly to emit flat structural locations.
/// Runs in O(N) time with zero allocations on the source text.
pub fn scan(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut pos = 0;

    while pos < bytes.len() {
        // 1. Verilog Module Scope Boundaries
        if is_word_boundary(bytes, pos, b"endmodule") {
            tokens.push(Token {
                token_type: TokenType::Close,
                span: pos..pos + 9,
            });
            pos += 9;
            continue;
        }
        if is_word_boundary(bytes, pos, b"module") {
            tokens.push(Token {
                token_type: TokenType::Open,
                span: pos..pos + 6,
            });
            pos += 6;
            continue;
        }

        // 2. Verilog Procedural Block Boundaries
        if is_word_boundary(bytes, pos, b"begin") {
            tokens.push(Token {
                token_type: TokenType::Open,
                span: pos..pos + 5,
            });
            pos += 5;
            continue;
        }
        
        if is_word_boundary(bytes, pos, b"end") {
            tokens.push(Token {
                token_type: TokenType::Close,
                span: pos..pos + 3,
            });
            pos += 3;
            continue;
        }

        // 3. Verilog Parallel Thread Boundaries
        if is_word_boundary(bytes, pos, b"fork") {
            tokens.push(Token {
                token_type: TokenType::Open,
                span: pos..pos + 4,
            });
            pos += 4;
            continue;
        }
        
        if is_word_boundary(bytes, pos, b"join") {
            tokens.push(Token {
                token_type: TokenType::Close,
                span: pos..pos + 4,
            });
            pos += 4;
            continue;
        }

        // 4. Verilog Preprocessor Directives
        if is_word_boundary(bytes, pos, b"`endif") {
            tokens.push(Token {
                token_type: TokenType::Close,
                span: pos..pos + 6,
            });
            pos += 6;
            continue;
        }
        
        if is_word_boundary(bytes, pos, b"`ifdef") {
            tokens.push(Token {
                token_type: TokenType::Open,
                span: pos..pos + 6,
            });
            pos += 6;
            continue;
        }
        
        if is_word_boundary(bytes, pos, b"`ifndef") {
            tokens.push(Token {
                token_type: TokenType::Open,
                span: pos..pos + 7,
            });
            pos += 7;
            continue;
        }

        
// 5. Skip Single-Line Comments Immediately
if bytes[pos..].starts_with(b"//") {
    pos += 2;
    while pos < bytes.len() && bytes[pos] != b'\n' {
        pos += 1;
    }
    continue;
}

// 6. Skip Multi-Line Block Comments Immediately
if bytes[pos..].starts_with(b"/*") {
    pos += 2;
    while pos < bytes.len() && !bytes[pos..].starts_with(b"*/") {
        pos += 1;
    }
    if pos < bytes.len() {
        pos += 2; // Advance past the closing '*/'
    }
    continue;
}
// 7. Skip Script-Style Single-Line Comments (# for Python/Shell/TOML)
if bytes[pos] == b'#' {
    pos += 1;
    while pos < bytes.len() && bytes[pos] != b'\n' {
        pos += 1;
    }
    continue;
}
// 8. Skip VHDL/SQL Style Single-Line Comments (-- for VHDL/SQL)
if bytes[pos..].starts_with(b"--") {
    pos += 2;
    while pos < bytes.len() && bytes[pos] != b'\n' {
        pos += 1;
    }
    continue;
}

 // 9. Skip Double-Quoted String Literals ("...")
 if bytes[pos] == b'"' {
     pos += 1;
     while pos < bytes.len() {
     if bytes[pos] == b'\\' {
         pos += 2;
       continue;
       }
      if bytes[pos] == b'"' {
          pos += 1;
          break;
       }
          pos += 1;
       }
        continue;
        }

   // 10. Skip Single-Quoted Character Literals ('x' or '\x'), preserving Rust lifetimes ('a)
    if bytes[pos] == b'\'' {
         if pos + 2 < bytes.len() && bytes[pos + 1] != b'\\' && bytes[pos + 2] == b'\'' {
             pos += 3;
             continue;
          }
          if pos + 3 < bytes.len() && bytes[pos + 1] == b'\\' && bytes[pos + 3] == b'\'' {
              pos += 4;
              continue;
          }
        }

        match bytes[pos] {
            // Skip layout padding entirely
            b' ' | b'\t' | b'\n' | b'\r' => {
                pos += 1;
            }
            // Structural Open Anchors
            b'{' | b'[' | b'(' => {
                tokens.push(Token {
                    token_type: TokenType::Open,
                    span: pos..pos + 1,
                });
                pos += 1;
            }
            // Structural Close Anchors
            b'}' | b']' | b')' => {
                tokens.push(Token {
                    token_type: TokenType::Close,
                    span: pos..pos + 1,
                });
                pos += 1;
            }
            // Statement Terminals
            b';' => {
                tokens.push(Token {
                    token_type: TokenType::Terminal,
                    span: pos..pos + 1,
                });
                pos += 1;
            }
            // Aggregate contiguous characters into a single spatial block boundary
            _ => {
                let start = pos;
                while pos < bytes.len()
                    && !matches!(
                        bytes[pos],
                        b' ' | b'\t' | b'\n' | b'\r' | b'{' | b'[' | b'(' | b'}' | b']' | b')' | b';'
                    )
                {
                    pos += 1;
                }
                tokens.push(Token {
                    token_type: TokenType::Identifier,
                    span: start..pos,
                });
            }
        }
    }

    tokens
}
