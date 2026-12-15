# ARA 611 · Notificações Inteligentes

![Demonstração da caixa de correio inteligente](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 611 — caixa de correio com bandeirinha">

**Os alertas certos, sem spam.** Uma caixa de correio com bandeirinhas de
prioridade: cada aviso é avaliado pelas suas regras e só levanta a
bandeirinha quando vale a pena. Rust puro, só biblioteca padrão, tudo local.

## O que faz

Motor de regras determinístico que decide, para cada evento
(`HH:MM|canal|prioridade|remetente|assunto`), entre:

- **entregar agora** — dentro das regras, urgente ou remetente VIP
- **agrupar** — mesmo remetente em 30 min vira um aviso só; ou estourou o
  limite de **3 entregas/hora por canal**
- **resumo (digest)** — prioridade baixa espera o boletim
- **adiar** — horário de silêncio **22:00–07:00** (urgente/VIP furam)
- **silenciar** — duplicada (mesmo remetente + assunto em 60 min)

Segredos no assunto são mascarados antes de qualquer saída:
`Codigo de confirmacao 483920` vira `Codigo de confirmacao ••••3920`.

## Demo (offline e determinística)

```console
$ ./bin/ara611 demo
ARA 611 · Notificações Inteligentes — demo offline (simulação local)
06:30 [adiar    ] email  boletim      Resumo da madrugada — horário de silêncio; entrega às 07:00
07:05 [entregar ] email  chefe        Relatório pronto para revisão — remetente VIP
07:10 [agrupar  ] email  chefe        Anexo do relatório — mesmo remetente em 30 min: vira um aviso só
07:35 [entregar ] sms    banco        Codigo de confirmacao ••••3920 — urgente fura a fila
07:40 [silenciar] sms    banco        Codigo de confirmacao ••••3920 — duplicada na janela de 60 min
08:15 [agrupar  ] email  newsletter   Novidades da semana — limite de 3 por hora no canal email
23:15 [entregar ] sms    mae          Liga quando puder, é importante — urgente fura a fila
Resumo: entregar 8 · agrupar 3 · digest 2 · adiar 2 · silenciar 1 (16 avisos)
```

![A caixa de correio, a bandeirinha e as cartas de decisão](assets/print.png)

![Decisões da demo por ação](assets/grafico.svg)

## Como rodar (CLI)

```bash
./bin/ara611 demo
./bin/ara611 avaliar exemplo/eventos.txt   # seus eventos, mesmo formato
./bin/ara611 regras                        # regras vigentes
./bin/ara611 grafico                       # regenera assets/grafico.svg
./bin/ara611 serve                         # caixa de correio web local
./bin/ara611 --help
```

Formato de `avaliar`: uma linha por evento,
`HH:MM|canal|prioridade|remetente|assunto`, com prioridade
`baixa|normal|alta|urgente`. Linhas com `#` são comentários.

## Interface web

`./bin/ara611 serve` sobe a caixa de correio em **http://127.0.0.1:6110/**
(só localhost): bandeirinha que levanta quando há entrega, cartas com selo
de decisão e um formulário para postar avisos de teste e ver a regra agir.

## API JSON (local)

| Rota | Descrição |
|---|---|
| `GET /` | interface da caixa de correio |
| `GET /api/health` | `{"status":"ok","agente":"ara611","versao":"1.0.0","porta":6110}` |
| `GET /api/demo` | eventos (mascarados) + decisões + contagens da demo |
| `POST /api/avaliar` | `{"eventos":[{"hora":"09:00","canal":"email","prioridade":"normal","remetente":"cliente","assunto":"..."}]}` |

## Testes

```bash
make test    # cargo test: regras, máscara, JSON, gráfico determinístico
make check   # testes + demo + gráfico byte a byte
```

## Privacidade

Local e privado por desenho: nenhum canal real é acionado, sem rede na
demo/testes/CI, sem crates externas. Integração externa real só com
URL/credencial que **você** indicar explicitamente fora da demo — a demo é
uma simulação rotulada, com dados fictícios, e segredos saem mascarados.

## Licença

MIT © 2026 allyxzs — ver [LICENSE](LICENSE).
