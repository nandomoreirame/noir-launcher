/// Evaluates a basic arithmetic expression safely without shell execution.
///
/// Returns `None` for empty strings, plain numbers without operators, invalid syntax,
/// or division by zero.
pub fn evaluate(input: &str) -> Option<String> {
    let trimmed = input.trim();
    let expr = trimmed.strip_prefix('=').unwrap_or(trimmed).trim();
    if expr.is_empty() {
        return None;
    }

    let tokens = tokenize(expr)?;
    let has_binary_op = tokens.iter().any(|t| {
        matches!(
            t,
            Token::Plus | Token::Minus | Token::Star | Token::Slash | Token::Percent | Token::Caret
        )
    });
    // Avoid hijacking plain numbers like "2048" unless explicitly prefixed with '='.
    if !trimmed.starts_with('=') && (!has_binary_op || tokens.len() < 3) {
        return None;
    }

    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
    };
    let value = parser.parse_expr()?;
    if parser.pos != parser.tokens.len() || !value.is_finite() {
        return None;
    }

    Some(format_number(value))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Num(f64),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
}

fn tokenize(input: &str) -> Option<Vec<Token>> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() || ch == '.' {
            let start = i;
            let mut dots = 0;
            while i < bytes.len() {
                let c = bytes[i] as char;
                if c.is_ascii_digit() {
                    i += 1;
                } else if c == '.' && dots == 0 {
                    dots += 1;
                    i += 1;
                } else {
                    break;
                }
            }
            let num: f64 = input[start..i].parse().ok()?;
            tokens.push(Token::Num(num));
            continue;
        }
        let tok = match ch {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '%' => Token::Percent,
            '^' => Token::Caret,
            '(' => Token::LParen,
            ')' => Token::RParen,
            _ => return None,
        };
        tokens.push(tok);
        i += 1;
    }

    Some(tokens)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<Token> {
        let tok = self.peek()?;
        self.pos += 1;
        Some(tok)
    }

    fn parse_expr(&mut self) -> Option<f64> {
        let mut left = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.next();
                    left += self.parse_term()?;
                }
                Token::Minus => {
                    self.next();
                    left -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Some(left)
    }

    fn parse_term(&mut self) -> Option<f64> {
        let mut left = self.parse_power()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => {
                    self.next();
                    left *= self.parse_power()?;
                }
                Token::Slash => {
                    self.next();
                    let right = self.parse_power()?;
                    if right == 0.0 {
                        return None;
                    }
                    left /= right;
                }
                Token::Percent => {
                    self.next();
                    let right = self.parse_power()?;
                    if right == 0.0 {
                        return None;
                    }
                    left %= right;
                }
                _ => break,
            }
        }
        Some(left)
    }

    fn parse_power(&mut self) -> Option<f64> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            let exp = self.parse_power()?;
            Some(base.powf(exp))
        } else {
            Some(base)
        }
    }

    fn parse_unary(&mut self) -> Option<f64> {
        match self.peek() {
            Some(Token::Plus) => {
                self.next();
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.next();
                Some(-self.parse_unary()?)
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Option<f64> {
        match self.next()? {
            Token::Num(n) => Some(n),
            Token::LParen => {
                let val = self.parse_expr()?;
                match self.next()? {
                    Token::RParen => Some(val),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

fn format_number(val: f64) -> String {
    let clean = if val.abs() < 1e-12 { 0.0 } else { val };
    if (clean - clean.round()).abs() < 1e-9 && clean.abs() < 1e15 {
        format!("{:.0}", clean.round())
    } else {
        let formatted = format!("{:.6}", clean);
        formatted
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_basic_arithmetic_and_precedence() {
        assert_eq!(evaluate("2 + 2"), Some("4".to_string()));
        assert_eq!(evaluate("2 + 2 * 10"), Some("22".to_string()));
        assert_eq!(evaluate("(2 + 2) * 10"), Some("40".to_string()));
        assert_eq!(evaluate("10 / 4"), Some("2.5".to_string()));
        assert_eq!(evaluate("-5 + 12"), Some("7".to_string()));
        assert_eq!(evaluate("2^8"), Some("256".to_string()));
        assert_eq!(evaluate("10 % 3"), Some("1".to_string()));
        assert_eq!(evaluate("= 42"), Some("42".to_string()));
    }

    #[test]
    fn rejects_non_math_and_single_numbers() {
        assert_eq!(evaluate(""), None);
        assert_eq!(evaluate("42"), None);
        assert_eq!(evaluate("firefox"), None);
        assert_eq!(evaluate("10 / 0"), None);
        assert_eq!(evaluate("2 + "), None);
    }

    #[test]
    fn evaluates_calculator_acceptance_examples() {
        for (input, expected) in [
            ("2+2*10", "22"),
            ("(1+2)*3", "9"),
            ("-5+2", "-3"),
            ("2^10", "1024"),
            ("7%3", "1"),
            ("1/3", "0.333333"),
            ("=2048", "2048"),
        ] {
            assert_eq!(evaluate(input).as_deref(), Some(expected), "{input}");
        }
    }

    #[test]
    fn rejects_invalid_and_non_finite_expressions() {
        for input in ["10/0", "0/0", "2+", "*3", "(1+2", "1+2)", "10^400"] {
            assert_eq!(evaluate(input), None, "{input}");
        }
    }
}
