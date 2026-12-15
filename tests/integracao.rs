use ara611::grafico::grafico_svg;
use ara611::json::{self, Valor};
use ara611::nucleo::{
    avaliar, contagens, demo, hora_texto, mascarar, parse_eventos, parse_hora, Regras,
    EVENTOS_DEMO,
};

#[test]
fn demo_valores_fixos() {
    let decisoes = demo();
    assert_eq!(decisoes.len(), 16);
    let c = contagens(&decisoes);
    assert_eq!(
        c,
        vec![
            ("entregar", 8),
            ("agrupar", 3),
            ("digest", 2),
            ("adiar", 2),
            ("silenciar", 1)
        ]
    );
}

#[test]
fn demo_mascara_codigo_do_banco() {
    let decisoes = demo();
    let banco: Vec<_> = decisoes.iter().filter(|d| d.remetente == "banco").collect();
    assert_eq!(banco[0].assunto, "Codigo de confirmacao ••••3920");
    assert_eq!(banco[0].acao, "entregar");
    assert_eq!(banco[1].acao, "silenciar");
}

#[test]
fn silencio_adia_mas_urgente_fura() {
    let eventos = parse_eventos(
        "23:00|chat|normal|amigo|oi\n23:05|sms|urgente|mae|liga\n06:59|email|normal|loja|x\n07:00|email|normal|loja|y\n",
    )
    .unwrap();
    let d = avaliar(&eventos, &Regras::default());
    assert_eq!(d[0].acao, "adiar");
    assert_eq!(d[1].acao, "entregar");
    assert_eq!(d[2].acao, "adiar");
    assert_eq!(d[3].acao, "entregar");
}

#[test]
fn limite_por_hora_agrupa() {
    let eventos = parse_eventos(
        "09:00|email|normal|a|1\n09:05|email|normal|b|2\n09:10|email|normal|c|3\n09:15|email|normal|d|4\n",
    )
    .unwrap();
    let d = avaliar(&eventos, &Regras::default());
    assert_eq!(d[3].acao, "agrupar");
    assert!(d[3].motivo.contains("limite de 3"));
}

#[test]
fn mesmo_remetente_agrupa_e_baixa_vai_digest() {
    let eventos =
        parse_eventos("09:00|chat|normal|grupo|a\n09:10|chat|normal|grupo|b\n09:20|app|baixa|loja|promo\n")
            .unwrap();
    let d = avaliar(&eventos, &Regras::default());
    assert_eq!(d[1].acao, "agrupar");
    assert_eq!(d[2].acao, "digest");
}

#[test]
fn parse_erros_e_hora() {
    assert_eq!(parse_hora("07:05").unwrap(), 425);
    assert_eq!(hora_texto(425), "07:05");
    assert!(parse_hora("25:00").is_err());
    assert!(parse_eventos("09:00|email|normal|a").is_err());
    assert!(parse_eventos("09:00|email|altissima|a|b").is_err());
    assert_eq!(parse_eventos(EVENTOS_DEMO).unwrap().len(), 16);
}

#[test]
fn mascarar_variantes() {
    assert_eq!(mascarar("token abc123456789 fim"), "token ••••6789 fim");
    assert_eq!(mascarar("reunião às 15h"), "reunião às 15h");
}

#[test]
fn json_parser_e_escape() {
    let v = json::parse(r#"{"eventos":[{"hora":"09:00","n":3}],"ok":true}"#).unwrap();
    assert_eq!(v.get("ok"), Some(&Valor::Bool(true)));
    assert_eq!(
        v.get("eventos").unwrap().lista().unwrap()[0]
            .get("hora")
            .unwrap()
            .texto(),
        Some("09:00")
    );
    assert!(json::parse("{quebrado").is_err());
    assert_eq!(json::escapar("a\"b\nç"), "\"a\\\"b\\nç\"");
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("entregar agora"));
}
