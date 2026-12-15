//! JSON mínimo (parser + escape) só com a biblioteca padrão.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
}

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    _origem: &'a str,
}

impl<'a> Parser<'a> {
    fn espiar(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn pular_espacos(&mut self) {
        while matches!(self.espiar(), Some(c) if c.is_whitespace()) {
            self.pos += 1;
        }
    }
    fn esperar(&mut self, c: char) -> Result<(), String> {
        self.pular_espacos();
        if self.espiar() == Some(c) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperado '{c}' na posição {}", self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.pular_espacos();
        match self.espiar() {
            Some('{') => {
                self.pos += 1;
                let mut pares = Vec::new();
                self.pular_espacos();
                if self.espiar() == Some('}') {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = match self.valor()? {
                        Valor::Texto(s) => s,
                        _ => return Err("chave de objeto deve ser texto".into()),
                    };
                    self.esperar(':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.pular_espacos();
                    match self.espiar() {
                        Some(',') => self.pos += 1,
                        Some('}') => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        _ => return Err("esperado ',' ou '}'".into()),
                    }
                }
            }
            Some('[') => {
                self.pos += 1;
                let mut itens = Vec::new();
                self.pular_espacos();
                if self.espiar() == Some(']') {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.pular_espacos();
                    match self.espiar() {
                        Some(',') => self.pos += 1,
                        Some(']') => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err("esperado ',' ou ']'".into()),
                    }
                }
            }
            Some('"') => Ok(Valor::Texto(self.texto()?)),
            Some(c) if c == '-' || c.is_ascii_digit() => {
                let inicio = self.pos;
                while matches!(self.espiar(), Some(c) if c.is_ascii_digit() || "-+.eE".contains(c)) {
                    self.pos += 1;
                }
                let trecho: String = self.chars[inicio..self.pos].iter().collect();
                trecho
                    .parse::<f64>()
                    .map(Valor::Numero)
                    .map_err(|_| format!("número inválido: {trecho}"))
            }
            Some(_) => {
                for (palavra, valor) in [
                    ("true", Valor::Bool(true)),
                    ("false", Valor::Bool(false)),
                    ("null", Valor::Nulo),
                ] {
                    let fim = self.pos + palavra.len();
                    if self.chars.len() >= fim
                        && self.chars[self.pos..fim].iter().collect::<String>() == palavra
                    {
                        self.pos = fim;
                        return Ok(valor);
                    }
                }
                Err(format!("valor inválido na posição {}", self.pos))
            }
            None => Err("fim inesperado do JSON".into()),
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar('"')?;
        let mut saida = String::new();
        loop {
            match self.espiar() {
                None => return Err("texto sem fechamento".into()),
                Some('"') => {
                    self.pos += 1;
                    return Ok(saida);
                }
                Some('\\') => {
                    self.pos += 1;
                    match self.espiar() {
                        Some('n') => saida.push('\n'),
                        Some('t') => saida.push('\t'),
                        Some('r') => saida.push('\r'),
                        Some('u') => {
                            let hex: String =
                                self.chars[self.pos + 1..self.pos + 5].iter().collect();
                            let codigo = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "escape \\u inválido".to_string())?;
                            saida.push(char::from_u32(codigo).unwrap_or('�'));
                            self.pos += 4;
                        }
                        Some(c) => saida.push(c),
                        None => return Err("escape incompleto".into()),
                    }
                    self.pos += 1;
                }
                Some(c) => {
                    saida.push(c);
                    self.pos += 1;
                }
            }
        }
    }
}

pub fn parse(texto: &str) -> Result<Valor, String> {
    let mut parser = Parser {
        chars: texto.chars().collect(),
        pos: 0,
        _origem: texto,
    };
    let valor = parser.valor()?;
    parser.pular_espacos();
    if parser.pos != parser.chars.len() {
        return Err("conteúdo extra após o JSON".into());
    }
    Ok(valor)
}

pub fn escapar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len() + 2);
    saida.push('"');
    for c in texto.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida.push('"');
    saida
}
