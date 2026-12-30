# Fio

Um auxiliar de estudo calmo, para qualquer pessoa adulta e qualquer assunto. Um passo por vez, com o Gemini por trás.

![Tela de uma explicação no Fio](docs/telas/explain.png)

## Baixar (Windows)

1. Baixe o **`fio.exe`** na [página da versão mais recente](https://github.com/Arthur-galvao/fio-tutor/releases/latest).
2. Abra o arquivo. O programa ainda não tem assinatura digital, então o Windows pode mostrar um aviso azul. Se você baixou desta página, clique em **Mais informações** e depois em **Executar assim mesmo**.
3. O Fio instala o Antigravity, do Google, e abre o navegador para você entrar na sua conta. Ele não vê a sua senha.

Quer só espiar? Na primeira tela, clique em **Ver uma aula de exemplo**: não precisa de conta.

## Baixar (Linux)

Feito para o Ubuntu 22.04 ou mais novo, em computadores de 64 bits. Em sistemas parecidos, como o Mint, deve funcionar, mas ainda não testamos.

1. Baixe o arquivo que termina em **`.deb`** na [página da versão mais recente](https://github.com/Arthur-galvao/fio-tutor/releases/latest).
2. Dê dois cliques nele e clique em **Instalar**. Se não abrir um instalador, clique com o botão direito e escolha abrir com a loja de programas, ou abra o Terminal na pasta Downloads e rode `sudo apt install ./fio-tutor_*_amd64.deb`.
3. Procure **Fio** no menu de programas.

Em outras distribuições, baixe o **`fio-tutor-linux-x86_64.tar.gz`**, extraia e siga o `LEIA-ME.txt`.

## Usar no app do Gemini (também no celular)

Prefere não instalar nada? Dá para colocar o Fio dentro do app do Gemini, com a sua conta Google. Você envia um arquivo, uma vez só, e ele monta a trilha, dá a aula e faz as revisões na conversa. Não tem a constelação nem os desenhos que se mexem. [Veja como](gemini/README.md).

## Como funciona

- Você diz o que quer aprender e quanto tempo tem.
- **Usar meu material** (opcional): cole um texto ou abra um `.txt`/`.md` e a aula é feita em cima dele (até 40 mil caracteres; PDF ainda não).
- O Fio explica um pedaço, pergunta e responde ao que você escreveu.
- Quando ajuda, a explicação vem com um desenho ou gráfico que você pode mexer.
- **Travou?** Ele dá uma pista em vez da resposta. **Já sabe?** Ele pula para algo mais difícil.
- **Parar por hoje** guarda o seu lugar, sem punir quem some por uns dias.
- As revisões voltam aos poucos, com limite por dia, e funcionam sem internet.

O Fio não pergunta diagnóstico: ele se adapta ao que você acerta e à ajuda que pede.

## Estado: versão de teste

- Testado no Windows 11 com um agente simulado. **O login e a aula com uma conta real ainda não foram testados.**
- Linux: a cada mudança, um servidor automático compila e testa o programa no Ubuntu 22.04, abre a janela com a aula de exemplo em uma tela virtual e instala o `.deb` em um Ubuntu 24.04 limpo. **Ainda não foi testado em um computador Linux de verdade** (nem no Wayland, padrão do Ubuntu), nem o instalador do Antigravity no Linux.
- Que ele faça aprender mais rápido é uma **hipótese**, ainda não medida. As fontes e o que falta conferir estão em [docs/ENSINO.md](docs/ENSINO.md).
- Não é tratamento nem substitui acompanhamento profissional. Para maiores de 18 anos.

## Privacidade

Seu histórico fica no seu computador. Durante a aula, o assunto, suas respostas e o ponto onde você parou vão para o Google, pelo Antigravity, e usam a cota da sua conta. Um texto seu vai junto e fica guardado no computador para as próximas aulas do mesmo assunto, até você apagar na primeira tela. O Fio não lê nem guarda as credenciais do Google e não é um produto do Google.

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
