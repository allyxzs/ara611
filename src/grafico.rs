//! Gráfico SVG determinístico gerado pelo próprio agente.
use crate::nucleo::{contagens, demo};

fn esc(texto: &str) -> String {
    texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let decisoes = demo();
    let contagens = contagens(&decisoes);
    let maximo = contagens.iter().map(|(_, n)| *n).max().unwrap_or(1) as f64;
    let cores = ["#c0392b", "#e67e22", "#7d6608", "#2e5f7a", "#5d6d7e"];
    let rotulos = [
        "entregar agora",
        "agrupar",
        "resumo (digest)",
        "adiar p/ 07:00",
        "silenciar",
    ];
    let mut svg = String::new();
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n");
    svg.push_str("<rect width=\"820\" height=\"460\" fill=\"#f7f1e1\"/>\n");
    svg.push_str("<text x=\"40\" y=\"46\" font-family=\"Georgia,serif\" font-size=\"25\" fill=\"#7b241c\">ARA 611 · Notificações Inteligentes</text>\n");
    svg.push_str("<text x=\"40\" y=\"74\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#5d4037\">decisões da demo offline: 16 avisos, sem spam</text>\n");
    for (i, ((_, n), cor)) in contagens.iter().zip(cores.iter()).enumerate() {
        let y = 112 + i * 58;
        let largura = 500.0 * (*n as f64) / maximo;
        svg.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#3e2723\">{}</text>\n",
            y + 20,
            esc(rotulos[i])
        ));
        svg.push_str(&format!(
            "<rect x=\"230\" y=\"{y}\" width=\"{largura:.1}\" height=\"26\" rx=\"4\" fill=\"{cor}\"/>\n"
        ));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"16\" fill=\"#3e2723\">{n}</text>\n",
            242.0 + largura,
            y + 20
        ));
    }
    svg.push_str("<text x=\"40\" y=\"436\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#8d6e63\">silêncio 22:00–07:00 · limite 3/hora/canal · agrupar em 30 min · segredos mascarados</text>\n");
    svg.push_str("</svg>\n");
    svg
}
