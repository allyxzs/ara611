//! Núcleo do ARA 611 — motor de regras de notificações (offline, determinístico).
//!
//! Decide, para cada evento, entre entregar agora, agrupar, mandar para o
//! resumo (digest), adiar (horário de silêncio) ou silenciar (duplicada).
//! Segredos no assunto são mascarados antes de qualquer saída. Nenhuma
//! integração externa é chamada: canais reais só com URL/credencial que o
//! usuário indicar explicitamente, fora da demo/testes.

#[derive(Debug, Clone, PartialEq)]
pub struct Evento {
    pub minutos: u32, // minutos desde 00:00
    pub canal: String,
    pub prioridade: String, // baixa | normal | alta | urgente
    pub remetente: String,
    pub assunto: String,
}

#[derive(Debug, Clone)]
pub struct Regras {
    pub silencio_inicio: u32, // 22:00
    pub silencio_fim: u32,    // 07:00
    pub limite_por_hora: usize,
    pub janela_agrupar_min: u32,
    pub janela_duplicada_min: u32,
    pub vips: Vec<String>,
}

impl Default for Regras {
    fn default() -> Self {
        Regras {
            silencio_inicio: 22 * 60,
            silencio_fim: 7 * 60,
            limite_por_hora: 3,
            janela_agrupar_min: 30,
            janela_duplicada_min: 60,
            vips: vec!["chefe".into(), "mae".into(), "banco".into()],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Decisao {
    pub hora: String,
    pub canal: String,
    pub remetente: String,
    pub assunto: String, // já mascarado
    pub acao: String,    // entregar | agrupar | digest | adiar | silenciar
    pub motivo: String,
}

pub fn hora_texto(minutos: u32) -> String {
    format!("{:02}:{:02}", (minutos / 60) % 24, minutos % 60)
}

pub fn parse_hora(texto: &str) -> Result<u32, String> {
    let mut partes = texto.trim().split(':');
    let h: u32 = partes
        .next()
        .and_then(|p| p.parse().ok())
        .filter(|h| *h < 24)
        .ok_or_else(|| format!("hora inválida: {texto}"))?;
    let m: u32 = partes
        .next()
        .and_then(|p| p.parse().ok())
        .filter(|m| *m < 60)
        .ok_or_else(|| format!("minuto inválido: {texto}"))?;
    if partes.next().is_some() {
        return Err(format!("hora inválida: {texto}"));
    }
    Ok(h * 60 + m)
}

/// Mascara segredos: sequências longas de dígitos e valores após
/// `token=`/`codigo:`/`senha=` viram ••••1234 (só os 4 últimos).
pub fn mascarar(texto: &str) -> String {
    let mut saida = String::new();
    let mut palavra = String::new();
    let fechar = |palavra: &mut String, saida: &mut String| {
        if palavra.is_empty() {
            return;
        }
        let digitos = palavra.chars().filter(|c| c.is_ascii_digit()).count();
        let eh_segredo = digitos >= 6 && digitos * 2 >= palavra.chars().count();
        if eh_segredo {
            let ultimos: String = palavra.chars().rev().take(4).collect::<Vec<_>>()
                .into_iter().rev().collect();
            saida.push_str("••••");
            saida.push_str(&ultimos);
        } else {
            saida.push_str(palavra);
        }
        palavra.clear();
    };
    for c in texto.chars() {
        if c.is_alphanumeric() || c == '-' || c == '_' {
            palavra.push(c);
        } else {
            fechar(&mut palavra, &mut saida);
            saida.push(c);
        }
    }
    fechar(&mut palavra, &mut saida);
    saida
}

fn em_silencio(minutos: u32, regras: &Regras) -> bool {
    if regras.silencio_inicio > regras.silencio_fim {
        minutos >= regras.silencio_inicio || minutos < regras.silencio_fim
    } else {
        minutos >= regras.silencio_inicio && minutos < regras.silencio_fim
    }
}

fn prioridade_valida(p: &str) -> bool {
    matches!(p, "baixa" | "normal" | "alta" | "urgente")
}

/// Analisa o formato de linha `HH:MM|canal|prioridade|remetente|assunto`.
pub fn parse_eventos(texto: &str) -> Result<Vec<Evento>, String> {
    let mut eventos = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let campos: Vec<&str> = linha.splitn(5, '|').collect();
        if campos.len() != 5 {
            return Err(format!("linha {}: esperado HH:MM|canal|prioridade|remetente|assunto", i + 1));
        }
        let prioridade = campos[2].trim().to_lowercase();
        if !prioridade_valida(&prioridade) {
            return Err(format!("linha {}: prioridade inválida: {}", i + 1, campos[2]));
        }
        eventos.push(Evento {
            minutos: parse_hora(campos[0])?,
            canal: campos[1].trim().to_lowercase(),
            prioridade,
            remetente: campos[3].trim().to_string(),
            assunto: campos[4].trim().to_string(),
        });
    }
    Ok(eventos)
}

pub fn avaliar(eventos: &[Evento], regras: &Regras) -> Vec<Decisao> {
    let mut ordenados: Vec<Evento> = eventos.to_vec();
    ordenados.sort_by_key(|e| e.minutos);
    let mut decisoes: Vec<Decisao> = Vec::new();
    let mut entregues: Vec<(u32, String, String)> = Vec::new(); // (min, canal, remetente)
    let mut vistos: Vec<(u32, String, String)> = Vec::new(); // (min, remetente, assunto)

    for e in &ordenados {
        let vip = regras.vips.iter().any(|v| v.eq_ignore_ascii_case(&e.remetente));
        let urgente = e.prioridade == "urgente";
        let duplicada = vistos.iter().any(|(min, rem, ass)| {
            rem == &e.remetente && ass == &e.assunto
                && e.minutos.saturating_sub(*min) <= regras.janela_duplicada_min
        });
        let (acao, motivo): (&str, String) = if duplicada {
            ("silenciar", "duplicada na janela de 60 min".into())
        } else if em_silencio(e.minutos, regras) && !urgente && !vip {
            ("adiar", format!("horário de silêncio; entrega às {}", hora_texto(regras.silencio_fim)))
        } else if e.prioridade == "baixa" && !vip {
            ("digest", "prioridade baixa vai para o resumo".into())
        } else if !urgente
            && entregues.iter().any(|(min, _, rem)| {
                rem == &e.remetente
                    && e.minutos.saturating_sub(*min) <= regras.janela_agrupar_min
            })
        {
            ("agrupar", "mesmo remetente em 30 min: vira um aviso só".into())
        } else if !urgente
            && !vip
            && entregues
                .iter()
                .filter(|(min, canal, _)| {
                    canal == &e.canal && e.minutos.saturating_sub(*min) < 60
                })
                .count()
                >= regras.limite_por_hora
        {
            ("agrupar", format!("limite de {} por hora no canal {}", regras.limite_por_hora, e.canal))
        } else if urgente || vip {
            ("entregar", if urgente { "urgente fura a fila".into() } else { "remetente VIP".into() })
        } else {
            ("entregar", "dentro das regras".into())
        };
        if acao == "entregar" {
            entregues.push((e.minutos, e.canal.clone(), e.remetente.clone()));
        }
        vistos.push((e.minutos, e.remetente.clone(), e.assunto.clone()));
        decisoes.push(Decisao {
            hora: hora_texto(e.minutos),
            canal: e.canal.clone(),
            remetente: e.remetente.clone(),
            assunto: mascarar(&e.assunto),
            acao: acao.to_string(),
            motivo,
        });
    }
    decisoes
}

pub fn contagens(decisoes: &[Decisao]) -> Vec<(&'static str, usize)> {
    ["entregar", "agrupar", "digest", "adiar", "silenciar"]
        .iter()
        .map(|acao| (*acao, decisoes.iter().filter(|d| &d.acao == acao).count()))
        .collect()
}

pub const EVENTOS_DEMO: &str = "\
06:30|email|normal|boletim|Resumo da madrugada
07:05|email|normal|chefe|Relatório pronto para revisão
07:10|email|normal|chefe|Anexo do relatório
07:12|chat|alta|mae|Foto do almoço de domingo
07:15|chat|normal|grupo|Alguém viu o jogo?
07:20|chat|normal|grupo|Meme do jogo
07:25|app|baixa|loja|Promoção relâmpago
07:30|app|baixa|loja|Cupom de frete grátis
07:35|sms|urgente|banco|Codigo de confirmacao 483920
07:40|sms|urgente|banco|Codigo de confirmacao 483920
08:00|email|normal|cliente|Proposta aprovada
08:05|email|normal|cliente2|Contrato assinado
08:10|email|normal|fornecedor|Nota fiscal emitida
08:15|email|normal|newsletter|Novidades da semana
23:10|chat|normal|amigo|Bora jogar?
23:15|sms|urgente|mae|Liga quando puder, é importante
";

pub fn demo() -> Vec<Decisao> {
    let eventos = parse_eventos(EVENTOS_DEMO).expect("demo válida");
    avaliar(&eventos, &Regras::default())
}
