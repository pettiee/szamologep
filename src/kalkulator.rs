//! A számológép „agya”: kifejezések elemzése és kiértékelése.
//!
//! Tudja: + - * / % ^, zárójelek, műveleti sorrend, tizedespont (a vessző ezres elválasztó),
//! függvények (gyok, sin, cos, tan, abs, ln, log), állandók (pi, e) és az
//! előző eredmény (ans).

/// A kifejezést elemző (parser) struktúra: a bemenet karakterei és az aktuális pozíció.
struct Parser {
    chars: Vec<char>,
    pos: usize,
    ans: f64,
}

impl Parser {
    fn new(input: &str, ans: f64) -> Self {
        Parser {
            chars: input.chars().collect(),
            pos: 0,
            ans,
        }
    }

    /// Átugorja a szóközöket, és visszaadja a következő karaktert (ha van).
    fn peek(&mut self) -> Option<char> {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
        self.chars.get(self.pos).copied()
    }

    /// Ha a következő karakter `c`, elfogyasztja és igazat ad vissza.
    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    /// A teljes bemenet kiértékelése.
    fn parse(&mut self) -> Result<f64, String> {
        if self.peek().is_none() {
            return Err("Üres kifejezés.".into());
        }
        let value = self.expr()?;
        if let Some(c) = self.peek() {
            return Err(format!("Váratlan karakter: '{}'", c));
        }
        Ok(value)
    }

    /// összeadás és kivonás:  kifejezés = tag (('+' | '-') tag)*
    fn expr(&mut self) -> Result<f64, String> {
        let mut value = self.term()?;
        loop {
            if self.eat('+') {
                value += self.term()?;
            } else if self.eat('-') {
                value -= self.term()?;
            } else {
                return Ok(value);
            }
        }
    }

    /// szorzás, osztás, maradék:  tag = előjeles (('*' | '/' | '%') előjeles)*
    fn term(&mut self) -> Result<f64, String> {
        let mut value = self.unary()?;
        loop {
            if self.eat('*') || self.eat('×') {
                value *= self.unary()?;
            } else if self.eat('/') || self.eat(':') || self.eat('÷') {
                let rhs = self.unary()?;
                if rhs == 0.0 {
                    return Err("Nullával nem lehet osztani.".into());
                }
                value /= rhs;
            } else if self.eat('%') {
                let rhs = self.unary()?;
                if rhs == 0.0 {
                    return Err("Nullával nem lehet maradékot képezni.".into());
                }
                value %= rhs;
            } else {
                return Ok(value);
            }
        }
    }

    /// előjel:  előjeles = ('-' | '+') előjeles | hatvány
    /// (így -2^2 = -4, ahogy a matematikában szokás)
    fn unary(&mut self) -> Result<f64, String> {
        if self.eat('-') {
            Ok(-self.unary()?)
        } else if self.eat('+') {
            self.unary()
        } else {
            self.power()
        }
    }

    /// hatványozás, jobbról balra:  hatvány = alap ('^' előjeles)?
    /// (2^3^2 = 2^9 = 512)
    fn power(&mut self) -> Result<f64, String> {
        let base = self.primary()?;
        if self.eat('^') {
            let exp = self.unary()?;
            Ok(base.powf(exp))
        } else {
            Ok(base)
        }
    }

    /// szám, zárójeles kifejezés, állandó vagy függvényhívás
    fn primary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Some('(') => {
                self.pos += 1;
                let value = self.expr()?;
                if !self.eat(')') {
                    return Err("Hiányzik a záró zárójel: ')'".into());
                }
                Ok(value)
            }
            Some(c) if c.is_ascii_digit() || c == '.' || c == ',' => self.number(),
            Some(c) if c.is_alphabetic() => self.identifier(),
            Some(c) => Err(format!("Váratlan karakter: '{}'", c)),
            None => Err("A kifejezés váratlanul véget ért.".into()),
        }
    }

    /// szám beolvasása; a tizedesjel a pont, a vessző ezres elválasztó (kihagyjuk)
    fn number(&mut self) -> Result<f64, String> {
        let start = self.pos;
        let mut text = String::new();
        while let Some(&c) = self.chars.get(self.pos) {
            if c.is_ascii_digit() {
                text.push(c);
            } else if c == '.' {
                text.push('.');
            } else if c == ',' {
                // ezres elválasztó, pl. 1,000 = 1000
            } else {
                break;
            }
            self.pos += 1;
        }
        // tudományos jelölés, pl. 1.5e20 (nagyon nagy eredmények így jelennek meg)
        if matches!(self.chars.get(self.pos), Some('e') | Some('E')) {
            let mut look = self.pos + 1;
            let mut exp = String::from("e");
            if let Some(&sign) = self.chars.get(look) {
                if sign == '-' || sign == '+' {
                    exp.push(sign);
                    look += 1;
                }
            }
            if self.chars.get(look).is_some_and(|c| c.is_ascii_digit()) {
                while let Some(&c) = self.chars.get(look) {
                    if !c.is_ascii_digit() {
                        break;
                    }
                    exp.push(c);
                    look += 1;
                }
                text.push_str(&exp);
                self.pos = look;
            }
        }
        text.parse::<f64>().map_err(|_| {
            let original: String = self.chars[start..self.pos].iter().collect();
            format!("Érvénytelen szám: '{}'", original)
        })
    }

    /// név beolvasása: állandó (pi, e, ans) vagy függvény (pl. gyok(9))
    fn identifier(&mut self) -> Result<f64, String> {
        let mut name = String::new();
        while let Some(&c) = self.chars.get(self.pos) {
            if c.is_alphanumeric() {
                name.push(c);
                self.pos += 1;
            } else {
                break;
            }
        }
        let name = name.to_lowercase();

        match name.as_str() {
            "pi" => return Ok(std::f64::consts::PI),
            "e" => return Ok(std::f64::consts::E),
            "ans" => return Ok(self.ans),
            _ => {}
        }

        if !self.eat('(') {
            return Err(format!("Ismeretlen név: '{}'", name));
        }
        let arg = self.expr()?;
        if !self.eat(')') {
            return Err("Hiányzik a záró zárójel: ')'".into());
        }

        match name.as_str() {
            "gyok" | "gyök" | "sqrt" => {
                if arg < 0.0 {
                    Err("Negatív számnak nincs valós négyzetgyöke.".into())
                } else {
                    Ok(arg.sqrt())
                }
            }
            // a szögfüggvények fokban számolnak, mint a legtöbb zsebszámológép
            "sin" => Ok(arg.to_radians().sin()),
            "cos" => Ok(arg.to_radians().cos()),
            "tan" => Ok(arg.to_radians().tan()),
            "abs" => Ok(arg.abs()),
            "ln" => {
                if arg <= 0.0 {
                    Err("A logaritmus csak pozitív számra értelmezett.".into())
                } else {
                    Ok(arg.ln())
                }
            }
            "log" | "lg" => {
                if arg <= 0.0 {
                    Err("A logaritmus csak pozitív számra értelmezett.".into())
                } else {
                    Ok(arg.log10())
                }
            }
            _ => Err(format!("Ismeretlen függvény: '{}'", name)),
        }
    }
}

/// Kiértékel egy kifejezést; az `ans` az előző eredmény.
pub fn evaluate(input: &str, ans: f64) -> Result<f64, String> {
    let value = Parser::new(input, ans).parse()?;
    if value.is_nan() {
        Err("Az eredmény nem értelmezhető.".into())
    } else if value.is_infinite() {
        Err("Az eredmény túl nagy.".into())
    } else {
        Ok(value)
    }
}

/// Az eredmény szép kiírása: egész számnál nincs tizedesjegy,
/// egyébként legfeljebb 10 tizedesjegy, tizedesponttal, ezres tagolás nélkül.
pub fn format_number(value: f64) -> String {
    // kerekítés, hogy pl. 0.1+0.2 eredménye 0.3 legyen és ne 0,30000000000000004
    let rounded = (value * 1e10).round() / 1e10;
    let value = if rounded == 0.0 { 0.0 } else { rounded }; // -0 helyett 0

    if value.abs() >= 1e15 || (value != 0.0 && value.abs() < 1e-10) {
        return format!("{:e}", value);
    }
    let mut text = format!("{:.10}", value);
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc(s: &str) -> String {
        match evaluate(s, 10.0) {
            Ok(v) => format_number(v),
            Err(e) => format!("Hiba: {}", e),
        }
    }

    #[test]
    fn alapmuveletek() {
        assert_eq!(calc("2 + 3 * 4"), "14");
        assert_eq!(calc("(2 + 3) * 4"), "20");
        assert_eq!(calc("10 / 4"), "2.5");
        assert_eq!(calc("10 : 4"), "2.5");
        assert_eq!(calc("7 % 3"), "1");
        assert_eq!(calc("0.1 + 0.2"), "0.3");
        assert_eq!(calc("1,000 * 2.5"), "2500");
        assert_eq!(calc("1,234,567.5 + 0.5"), "1234568");
    }

    #[test]
    fn hatvany_es_elojel() {
        assert_eq!(calc("2 ^ 10"), "1024");
        assert_eq!(calc("2 ^ 3 ^ 2"), "512");
        assert_eq!(calc("-2 ^ 2"), "-4");
        assert_eq!(calc("(-2) ^ 2"), "4");
        assert_eq!(calc("2 ^ -1"), "0.5");
        assert_eq!(calc("--3"), "3");
        assert_eq!(calc("3 * -2"), "-6");
    }

    #[test]
    fn fuggvenyek_es_allandok() {
        assert_eq!(calc("gyok(16)"), "4");
        assert_eq!(calc("sin(30)"), "0.5");
        assert_eq!(calc("cos(90)"), "0");
        assert_eq!(calc("log(1000)"), "3");
        assert_eq!(calc("ln(e)"), "1");
        assert_eq!(calc("pi"), "3.1415926536");
        assert_eq!(calc("ans * 2"), "20");
        assert_eq!(calc("abs(-5)"), "5");
        assert_eq!(calc("1.5e3 + 1"), "1501");
        assert_eq!(calc("2e-1"), "0.2");
    }

    #[test]
    fn hibak() {
        assert_eq!(calc("1 / 0"), "Hiba: Nullával nem lehet osztani.");
        assert_eq!(calc("(1 + 2"), "Hiba: Hiányzik a záró zárójel: ')'");
        assert_eq!(calc("2 +"), "Hiba: A kifejezés váratlanul véget ért.");
        assert_eq!(calc("gyok(-1)"), "Hiba: Negatív számnak nincs valós négyzetgyöke.");
        assert_eq!(calc("foo"), "Hiba: Ismeretlen név: 'foo'");
        assert_eq!(calc("2 $ 3"), "Hiba: Váratlan karakter: '$'");
        assert_eq!(calc("1.2.3"), "Hiba: Érvénytelen szám: '1.2.3'");
    }
}
