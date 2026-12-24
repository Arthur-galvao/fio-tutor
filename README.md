# Fio

Um auxiliar de estudo calmo, para qualquer assunto, pensado para adultos com TDAH e altas habilidades. Um passo por vez, com o Gemini por trás.

![Tela de uma explicação no Fio](docs/telas/explain.png)

## Baixar (Windows)

1. Baixe o **`fio.exe`** na [página da versão mais recente](https://github.com/Arthur-galvao/fio-tutor/releases/latest).
2. Abra o arquivo. O programa ainda não tem assinatura digital, então o Windows pode mostrar um aviso azul. Se você baixou desta página, clique em **Mais informações** e depois em **Executar assim mesmo**.
3. O Fio instala o Antigravity, do Google, e abre o navegador para você entrar na sua conta. Ele não vê a sua senha.

Quer só espiar? Na primeira tela, clique em **Ver uma aula de exemplo**: não precisa de conta.

## Como funciona

- Você diz o que quer aprender e quanto tempo tem.
- O Fio explica um pedaço, pergunta e responde ao que você escreveu.
- **Travou?** Ele dá uma pista em vez da resposta. **Já sabe?** Ele pula para algo mais difícil.
- **Parar por hoje** guarda o seu lugar, sem punir quem some por uns dias.
- As revisões voltam aos poucos, com limite por dia, e funcionam sem internet.

O Fio não pergunta diagnóstico: ele se adapta ao que você acerta e à ajuda que pede.

## Estado: versão de teste

- Testado no Windows 11 com um agente simulado. **O login e a aula com uma conta real ainda não foram testados.**
- Linux: o código foi escrito para funcionar, mas ainda não foi testado, e não há pacote pronto.
- Que ele faça aprender mais rápido é uma **hipótese**, ainda não medida. As fontes e o que falta conferir estão em [docs/ENSINO.md](docs/ENSINO.md).
- Não é tratamento nem substitui acompanhamento profissional. Para maiores de 18 anos.

## Privacidade

Seu histórico fica no seu computador. Durante a aula, o assunto, suas respostas e o ponto onde você parou vão para o Google, pelo Antigravity, e usam a cota da sua conta. O Fio não lê nem guarda as credenciais do Google e não é um produto do Google.

## Para desenvolver

Precisa do [Rust](https://rustup.rs). A interface usa [Rune](https://github.com/anomalyco/rune).

```sh
cd core && cargo test
cd ../ui && cargo test
cargo build --release
```

No PowerShell, `$env:FIO_DEMO=1; cargo run` abre a aula de exemplo sem chamar o Antigravity. A organização do código está em [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Licença

[MIT](LICENSE). As licenças dos componentes incluídos acompanham cada versão.
