//! CLI + servidor local do ARA 611 (só 127.0.0.1:6110, sem rede externa).
use ara611::grafico::grafico_svg;
use ara611::json::{self, Valor};
use ara611::nucleo::{avaliar, contagens, demo, hora_texto, parse_eventos, parse_hora, Decisao, Evento, Regras, EVENTOS_DEMO};
use ara611::{PORTA, VERSAO};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::ExitCode;

fn imprimir(decisoes: &[Decisao]) {
    for d in decisoes {
        println!("{} [{:<9}] {:<6} {:<12} {} — {}", d.hora, d.acao, d.canal, d.remetente, d.assunto, d.motivo);
    }
    let resumo: Vec<String> = contagens(decisoes)
        .iter()
        .map(|(acao, n)| format!("{acao} {n}"))
        .collect();
    println!("Resumo: {} ({} avisos)", resumo.join(" · "), decisoes.len());
}

fn decisoes_json(decisoes: &[Decisao], eventos: Option<&[Evento]>) -> String {
    let itens: Vec<String> = decisoes
        .iter()
        .map(|d| {
            format!(
                "{{\"hora\":{},\"canal\":{},\"remetente\":{},\"assunto\":{},\"acao\":{},\"motivo\":{}}}",
                json::escapar(&d.hora),
                json::escapar(&d.canal),
                json::escapar(&d.remetente),
                json::escapar(&d.assunto),
                json::escapar(&d.acao),
                json::escapar(&d.motivo)
            )
        })
        .collect();
    let contagens: Vec<String> = contagens(decisoes)
        .iter()
        .map(|(acao, n)| format!("{}:{n}", json::escapar(acao)))
        .collect();
    let eventos_json = match eventos {
        Some(lista) => {
            let itens: Vec<String> = lista
                .iter()
                .map(|e| {
                    format!(
                        "{{\"hora\":{},\"canal\":{},\"prioridade\":{},\"remetente\":{},\"assunto\":{}}}",
                        json::escapar(&hora_texto(e.minutos)),
                        json::escapar(&e.canal),
                        json::escapar(&e.prioridade),
                        json::escapar(&e.remetente),
                        // assunto da demo já sai mascarado também aqui
                        json::escapar(&ara611::nucleo::mascarar(&e.assunto))
                    )
                })
                .collect();
            format!(",\"eventos\":[{}]", itens.join(","))
        }
        None => String::new(),
    };
    format!(
        "{{\"decisoes\":[{}],\"contagens\":{{{}}}{}}}",
        itens.join(","),
        contagens.join(","),
        eventos_json
    )
}

fn eventos_do_json(corpo: &str) -> Result<Vec<Evento>, String> {
    let valor = json::parse(corpo)?;
    let lista = valor
        .get("eventos")
        .and_then(Valor::lista)
        .ok_or("esperado {\"eventos\": [...]}")?;
    let mut eventos = Vec::new();
    for item in lista {
        let campo = |nome: &str| {
            item.get(nome)
                .and_then(Valor::texto)
                .map(str::to_string)
                .ok_or_else(|| format!("evento sem campo {nome}"))
        };
        let prioridade = campo("prioridade")?.to_lowercase();
        if !matches!(prioridade.as_str(), "baixa" | "normal" | "alta" | "urgente") {
            return Err(format!("prioridade inválida: {prioridade}"));
        }
        eventos.push(Evento {
            minutos: parse_hora(&campo("hora")?)?,
            canal: campo("canal")?.to_lowercase(),
            prioridade,
            remetente: campo("remetente")?,
            assunto: campo("assunto")?,
        });
    }
    Ok(eventos)
}

fn responder(stream: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui abrir 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 611 · Caixa de Correio Inteligente em http://127.0.0.1:{porta}/ (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        let mut stream = match conexao {
            Ok(s) => s,
            Err(_) => continue,
        };
        std::thread::spawn(move || {
            let mut bruto = Vec::new();
            let mut buffer = [0u8; 8192];
            // lê cabeçalho e, se houver, o corpo pelo Content-Length
            let mut tamanho_corpo = 0usize;
            loop {
                match stream.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        bruto.extend_from_slice(&buffer[..n]);
                        let texto = String::from_utf8_lossy(&bruto);
                        if let Some(fim) = texto.find("\r\n\r\n") {
                            for linha in texto[..fim].lines() {
                                if linha.to_lowercase().starts_with("content-length:") {
                                    tamanho_corpo =
                                        linha[15..].trim().parse().unwrap_or(0);
                                }
                            }
                            if bruto.len() >= fim + 4 + tamanho_corpo {
                                break;
                            }
                        }
                        if bruto.len() > 1_000_000 {
                            break;
                        }
                    }
                }
            }
            let texto = String::from_utf8_lossy(&bruto).to_string();
            let mut partes = texto.splitn(2, "\r\n\r\n");
            let cabecalho = partes.next().unwrap_or("");
            let corpo = partes.next().unwrap_or("");
            let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
            let metodo = linha.next().unwrap_or("");
            let rota = linha.next().unwrap_or("");
            match (metodo, rota) {
                ("GET", "/") => responder(&mut stream, "200 OK", "text/html; charset=utf-8", ara611::web::PAGINA),
                ("GET", "/api/health") => responder(
                    &mut stream,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &format!("{{\"status\":\"ok\",\"agente\":\"ara611\",\"versao\":\"{VERSAO}\",\"porta\":{porta}}}"),
                ),
                ("GET", "/api/demo") => {
                    let eventos = parse_eventos(EVENTOS_DEMO).expect("demo válida");
                    let decisoes = avaliar(&eventos, &Regras::default());
                    responder(&mut stream, "200 OK", "application/json; charset=utf-8",
                              &decisoes_json(&decisoes, Some(&eventos)));
                }
                ("POST", "/api/avaliar") => match eventos_do_json(corpo) {
                    Ok(eventos) => {
                        let decisoes = avaliar(&eventos, &Regras::default());
                        responder(&mut stream, "200 OK", "application/json; charset=utf-8",
                                  &decisoes_json(&decisoes, None));
                    }
                    Err(erro) => responder(
                        &mut stream,
                        "400 Bad Request",
                        "application/json; charset=utf-8",
                        &format!("{{\"erro\":{}}}", json::escapar(&erro)),
                    ),
                },
                _ => responder(&mut stream, "404 Not Found", "application/json; charset=utf-8",
                               "{\"erro\":\"rota não encontrada\"}"),
            }
        });
    }
    Ok(())
}

const AJUDA: &str = "\
ARA 611 Notificações Inteligentes — os alertas certos, sem spam (127.0.0.1:6110)

Uso: ara611 <comando>
  demo                 demonstração determinística e offline (16 avisos)
  avaliar <arquivo>    avalia eventos HH:MM|canal|prioridade|remetente|assunto
  regras               mostra as regras vigentes
  grafico [arquivo]    gera o gráfico SVG (padrão: assets/grafico.svg)
  serve [--porta N]    sobe a caixa de correio web local
  --version | --help
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(String::as_str).unwrap_or("demo");
    let resultado: Result<(), String> = match comando {
        "demo" => {
            println!("ARA 611 · Notificações Inteligentes — demo offline (simulação local)");
            imprimir(&demo());
            println!("Nenhum canal real foi acionado; segredos saem mascarados (••••3920).");
            Ok(())
        }
        "avaliar" => match args.get(1) {
            Some(caminho) => std::fs::read_to_string(caminho)
                .map_err(|e| format!("não consegui ler {caminho}: {e}"))
                .and_then(|texto| parse_eventos(&texto))
                .map(|eventos| imprimir(&avaliar(&eventos, &Regras::default()))),
            None => Err("uso: ara611 avaliar <arquivo>".into()),
        },
        "regras" => {
            let r = Regras::default();
            println!("Silêncio: {}–{} (urgente/VIP furam)", hora_texto(r.silencio_inicio), hora_texto(r.silencio_fim));
            println!("Limite: {} entregas/hora por canal", r.limite_por_hora);
            println!("Agrupar: mesmo remetente em {} min", r.janela_agrupar_min);
            println!("Duplicada: mesmo remetente+assunto em {} min é silenciada", r.janela_duplicada_min);
            println!("Prioridade baixa: resumo (digest). VIPs: {}", r.vips.join(", "));
            Ok(())
        }
        "grafico" => {
            let caminho = args.get(1).map(String::as_str).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(caminho).parent() {
                if !pai.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(pai);
                }
            }
            std::fs::write(caminho, grafico_svg())
                .map_err(|e| format!("não consegui gravar {caminho}: {e}"))
                .map(|_| println!("gráfico gravado em {caminho}"))
        }
        "serve" => {
            let mut porta = PORTA;
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--porta" {
                    porta = args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(PORTA);
                    i += 1;
                }
                i += 1;
            }
            servir(porta)
        }
        "--version" | "-V" => {
            println!("ara611 {VERSAO}");
            Ok(())
        }
        "--help" | "-h" | "ajuda" => {
            print!("{AJUDA}");
            Ok(())
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    };
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            eprintln!("erro: {erro}");
            ExitCode::FAILURE
        }
    }
}
