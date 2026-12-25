# A — TDAH: atenção, memória, motivação e aprendizagem

> **Adendo (24/12/2026):** esta pesquisa começou olhando para adultos com TDAH e altas habilidades, e por isso o texto fala tanto desse público. O Fio é para qualquer pessoa adulta e qualquer assunto. Os resultados citados valem para quem participou de cada estudo; usar as mesmas ideias com todo mundo é uma aposta nossa, ainda não medida.

**Data-âncora:** 2026-12-23. **Corte de evidência:** 2026-12-23. **Versões mais recentes usadas:** NICE NG87 (atualizada em 2026-11-24); metanálises de 2026 para TCC em adultos, intervenções digitais baseadas em jogos, conectividade da DMN e intenções de implementação. Não há versão de software envolvida; as regras abaixo são de design.

**Decisão (uma frase):** para um tutor de IA baseado em Gemini para adolescentes e adultos com TDAH, o núcleo deve ser **recordação ativa até critério + planos “se-então” + automonitoramento + ensino explícito de organização/tempo + reforço imediato de esforço + blocos curtos com pausas e movimento opcionais**, entregue com **baixa vergonha** e **sem streaks punitivos**; a evidência é **[V]** para os quatro primeiros, e **[E]/[U]** (condicional) para duração ideal de blocos, espaçamento, exemplos resolvidos, escolha, interesse, apresentação multimodal e body doubling.

**Grau do pick:** **condicional**. As técnicas centrais têm evidência verificada em amostras com TDAH, mas várias técnicas populares (espaçamento, exemplos resolvidos, segmentação, escolha, interesse, multimodal, Pomodoro, body doubling) **não têm ensaio clínico diretamente em TDAH localizado nesta busca**. Isso é lacuna de cobertura, não prova de ineficácia.

---

## 0. Cartão de restrição/aceitação e primer (Step 0 e 0.5 do Fathom)

### 0.1 Cartão (rascunho revisado após o primer)

- **Pergunta e objetivo:** decidir a arquitetura instrucional de um tutor de IA (Gemini) para pessoas com TDAH, adolescentes e adultos, que melhore atenção, memória, motivação e aprendizagem. “Bom” = regras que (a) tenham sido medidas em amostras com TDAH ou, quando não houver, sejam explicitamente marcadas como extrapolação; (b) separem aprendizagem de engajamento/autopercepção; (c) não causem dano previsível.
- **Limites e condições:** produto educacional, **não** dispositivo médico; não substitui medicação, TCC ou avaliação clínica. Faixa etária assumida: adolescentes e adultos (13+), com possível uso por crianças mais velhas; tutoria em texto/voz, com notificações opcionais. Sem hardware especial assumido. Não foi informado idioma de interface; a pesquisa é em inglês e o relatório em pt-BR.
- **Desconhecidos que mudariam o ranking (e defaults adotados):** (1) faixa etária exata — default: teens e adultos, sem transferir automaticamente achados de universitários para adolescentes; (2) uso de medicação — default: permitir adaptação e registrar, sem inferir; (3) se o tutor pode enviar push/streaks — default: **não** como mecanismo de pressão. Nenhum desses muda o conjunto central de técnicas; muda a redação das regras e a necessidade de testar por subgrupo.
- **Forma da tarefa (bom vs ruim):** bom = regra acionável com população, n, efeito/CI, ano, DOI, rótulo e limite; ruim = lista de “dicas para TDAH” baseada em experiência, marketing ou estudos neurotípicos apresentados como se fossem de TDAH.
- **Critérios de eliminação (kill):** alegação sem fonte primária; estudo apenas em neurotípicos apresentado como se fosse em TDAH; efeito que desaparece com avaliador cego e é vendido como clínico; prática que aumente vergonha, sobrecarga ou dependência de notificação sem benefício demonstrado.

### 0.2 Primer (orientação, não evidência)

**Atributos de decisão (unidades/limiares):**
- **Efeito em aprendizagem:** recordação livre/cued recall, reconhecimento, retenção após 2 dias a 1 semana, desempenho em tarefa de classe; efeito padronizado (g, d, SMD) com IC 95%. Limiar prático: g ≥ 0,30 pequeno-médio; g ≥ 0,50 médio; mas julgar pelo IC e pelo cegamento.
- **Efeito em sintomas/comportamento:** sintomas de desatenção/hiperatividade por avaliador cego vs não cego; tarefa on-task; produtividade.
- **Transferência:** near transfer (tarefas parecidas) vs far transfer (notas, leitura, matemática, comportamento em sala).
- **Custo/atrito:** tempo de sessão, carga de notificações, necessidade de lembrete, abandono, vergonha percebida.
- **População:** idade, medicação, comorbidades (autismo, dislexia, ansiedade), diagnóstico clínico vs autodeclarado.

**Famílias e vocabulário (sinônimos/termos estrangeiros):** funções executivas (EF), memória de trabalho (working memory, WM), aversão a atraso (delay aversion), desconto temporal (delay discounting), sensibilidade a recompensa, regulação de estado/arousal, variabilidade de tempo de reação (RT variability), rede de modo padrão (DMN), segmentação de eventos, devaneio mental (mind wandering); recordação ativa (retrieval practice/self-testing/testing effect), prática distribuída (spacing), exemplos resolvidos (worked examples), segmentação/agrupamento (segmenting/chunking), feedback imediato vs atrasado, reforço (reinforcement), gamificação, intenções de implementação (planos se-então), automonitoramento (self-monitoring), treino de habilidades organizacionais (OST), TCC, body doubling, Pomodoro, aprendizagem multimodal, estilos de aprendizagem, treino cognitivo.

**Falhas e armadilhas de marketing:** “estilo de aprendizagem” (VAK); “dopamina detox”; “atenção de 8 segundos”; “hyperfocus é um superpoder”; “brain training melhora notas”; “gamificação = aprendizagem”; “feedback instantâneo sempre melhora”; “body doubling é comprovado”; “Pomodoro é o método científico para TDAH”; “multimodal = melhor para todos”.

**Hierarquia de evidência e instrumentos que provavelmente existem:** diretrizes (NICE), metanálises de ECRs, ECRs com avaliador cego, estudos quase-experimentais, séries de caso único (SSD), levantamentos de autorrelato, opinião de comunidade. Índices: PubMed/Europe PMC, Cochrane, PsycINFO/ERIC (não consultados diretamente), Crossref, OpenAlex, NICE.

**Nomes latentes (vocabulário de busca; não são candidatos até entrar pelos canais):** recordação ativa, prática espaçada, intercalação, exemplos resolvidos, fading, segmentação, sinalização, dupla codificação, intenções de implementação, automonitoramento, aprendizagem autorregulada, treino de habilidades organizacionais, TCC, body doubling, Pomodoro, gamificação, aprendizagem baseada em jogos, treino cognitivo, neurofeedback, prompts metacognitivos, externalização de memória, externalização do tempo, escolha/autonomia, valor utilitário, interesse, design universal para aprendizagem.

**O que o primer não resolveu:** se técnicas de instrução testadas em neurotípicos (espaçamento, exemplos resolvidos, segmentação) funcionam do mesmo modo em TDAH; dose ideal de pausa; efeito de notificações/streaks em TDAH; eficácia de tutoria por LLM em TDAH.

**Firewall do primer:** sites comunitários, listas “melhores apps” e páginas de clínicas só nominaram alegações e vocabulário; nenhuma recomendação deles foi usada como evidência.

---

## 1. Mecanismos: o que é sólido e o que é contestado

| Achado (claim) | População e n | Efeito (IC quando disponível) | Ano | DOI/URL | Rótulo | Design rule for the tutor |
|---|---|---|---|---|---|---|
| **Déficits de EF são reais em grupo, mas não universais nem necessários/suficientes para TDAH.** | 83 estudos; N=3.734 com TDAH e 2.969 controles (Willcutt et al.) | Todos os testes de EF com efeito médio; faixa **0,46–0,69**; mais fortes em inibição, vigilância, WM e planejamento | 2005 | https://doi.org/10.1016/j.biopsych.2005.02.006 | [V] | Assumir que EF/WM podem falhar, mas **não rotular** o usuário como “sem função executiva”; oferecer scaffold e permitir modo desafiador. |
| **Perfil neurocognitivo médio: efeito pequeno-médio, com grande variação por domínio.** | 34 metanálises, 253 SMDs (revisão de metanálises; Pievsky & McGrath) | Média **0,45** (DP 0,27); domínios de **0,35** (set shifting) a **0,66** (variabilidade de RT, ponderado por nº de estudos); WM **0,54** | 2018 | https://doi.org/10.1093/arclin/acx055 | [V] | Não construir o tutor sobre um único “déficit TDAH”; construir sobre **scaffolds ajustáveis**. |
| **Déficits de memória de trabalho aparecem em crianças e adultos.** | Kasper et al.: meta-análise de crianças; Alderson et al.: 38 estudos de adultos | Crianças: efeitos **grandes** em WM fonológica e visuoespacial; adultos: efeitos **moderados** em ambos os domínios (sem IC no resumo) | 2012; 2013 | https://doi.org/10.1016/j.cpr.2012.07.001 ; https://doi.org/10.1037/a0032371 | [V] | Reduzir itens simultâneos; mostrar instruções na tela; evitar exigir que o aluno “segure” passos na cabeça. |
| **Aversão a atraso/impulsividade de escolha: efeito médio, porém heterogêneo.** | 26 estudos/28 tarefas; N=4.320 (2.360 TDAH; 1.960 TD) | Impulsividade de escolha **g=0,47** | 2016 | https://doi.org/10.1016/j.cpr.2015.11.001 | [V] | Encurtar o intervalo entre ação e feedback; mostrar progresso e recompensa próxima; não interpretar baixa persistência como “falta de vontade”. |
| **Hiporresponsividade dopaminérgica/recompensa é uma hipótese plausível, não um fato simples.** | Revisão meta-analítica de fMRI de antecipação de recompensa; n de estudos não no resumo; Luman et al.: 7 modelos, 15 predições | Hiporreatividade ventral estriatal **d=0,48–0,58**; revisão de Luman: achados inconsistentes, subgrupo desconhecido | 2014; 2010; 2008 | https://doi.org/10.1016/j.neubiorev.2013.07.012 ; https://doi.org/10.1016/j.neubiorev.2009.11.021 ; https://doi.org/10.1111/j.1469-7610.2007.01851.x | [V] para os achados; [E] para a teoria | Usar recompensas frequentes e previsíveis, mas **não** vender “dopamina” como explicação; testar preferências individuais. |
| **Percepção de tempo: déficit de precisão e tendência a superestimar o tempo.** | 27 estudos; 1.620 com TDAH e 1.249 controles (Zheng et al.); 12 estudos (Nejati & Yazdani) | Acurácia **g>0,40**; precisão **g=0,66**; superestimação do tempo; pior em intervalos longos/prospectivos | 2022; 2020 | https://doi.org/10.1177/1087054720978557 ; https://doi.org/10.1080/09297049.2020.1712347 | [V] | Externalizar o tempo: timer visível, orçamento de tempo, marcos curtos; não confiar na estimativa interna do aluno. |
| **Conectividade da DMN está alterada, mas o modelo “DMN não desliga” é simplista.** | 20 estudos; 944 TDAH/1.121 controles (Sutcubasi et al.); 36 estudos, 989/878 (Shi et al., 2026) | DMN: conectividade **reduzida no núcleo (PCC)** e **elevada no dmPFC**; em crianças, DMN–controle reduzida; Shi: **DMN–DAN** e **SMN–VAN** reduzidas | 2020; 2026; revisão 2021 | https://doi.org/10.1080/15622975.2020.1775889 ; https://doi.org/10.1007/s00787-026-03122-3 ; https://doi.org/10.1089/brain.2020.0865 | [V] para os achados; [E] para o mecanismo | Minimizar gatilhos de devaneio (notificações, tarefas paralelas), fazer check-ins breves e trazer o aluno de volta sem punição. |
| **Variabilidade de tempo de reação é um marcador robusto, mas transdiagnóstico.** | 319 estudos (Kofler et al.); meta-análise de modelos de difusão (Karalunas et al.) | **g=0,76** em crianças/adolescentes e **0,46** em adultos; atenuada por estimulante **g=-0,74**, não por intervenções psicossociais; semelhante a controles clínicos; tau/drift **d=0,63–0,99** | 2013; 2014 | https://doi.org/10.1016/j.cpr.2013.06.001 ; https://doi.org/10.1111/jcpp.12217 | [V] | Ritmo mais interativo, novidade e pistas frequentes; aceitar oscilação de desempenho; não diagnosticar “falta de esforço” a partir de um erro. |
| **Heterogeneidade: subgrupos neuropsicológicos distintos.** | 96 com TDAH e 121 controles; 3 classes latentes (van Hulst et al.) | 3 subgrupos explicaram 87% do TDAH; **2 semelhantes a subgrupos controle**; 1 sem equivalente | 2015 | https://doi.org/10.1017/s0033291714001792 | [V] | Personalizar: oferecer “modo scaffold” e “modo desafio”; não aplicar o mesmo bloqueio a todos. |
| **Hyperfocus existe como autorrelato, mas não é específico nem bem definido.** | Hupfeld et al.: piloto n=251 + replicação n=372; Groen et al.: 1.124 saudáveis + 78 TDAH vs controles; Ashinoff & Abu-Akel: revisão | Mais sintomas de TDAH → mais hyperfocus autorrelatado; em comparação pareada, **sem diferença** em ocorrência/frequência/duração/pervasividade; menos em situações educacionais/sociais no TDAH | 2019; 2020; 2021 | https://doi.org/10.1007/s12402-018-0272-y ; https://doi.org/10.1016/j.ridd.2020.103789 ; https://doi.org/10.1007/s00426-019-01245-8 | [E] (autorrelato); [U] como “superpoder” | Não desenhar sessões longas “para pegar o hyperfocus”; incluir **limite de sessão, check de tempo e lembrete de pausa/sono**. |
| **Diferença na segmentação de eventos pode dificultar a organização do conteúdo.** | 75 universitários com TDAH e 79 sem (Ryan & Rogers) | Universitários com TDAH identificaram significativamente **mais eventos grandes** | 2021 | https://doi.org/10.1177/1087054718799929 | [V] (estudo único) | Marcar fronteiras explícitas (“fim da etapa 1”), usar títulos e resumos; não assumir que o aluno percebe a estrutura sozinho. |

**Leitura dos mecanismos:** o que é sólido: déficits cognitivos em grupo, aversão a atraso, variabilidade de RT, alterações de DMN, percepção temporal. O que é contestado: um único déficit causal, “dopamina baixa” como explicação, “DMN desligada”, “hyperfocus como superpoder”, universalidade dos déficits de EF e o próprio constructo hyperfocus. A implicação é **scaffold + adaptação + tempo externalizado**, não uma teoria única.

---

## 2. Técnicas: o que foi medido em amostras com TDAH (e o que só tem evidência neurotípica)

### 2.1 Recordação ativa / retrieval practice

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Retrieval practice até critério elimina a diferença de TDAH em definições de termos-chave.** | 58 universitários com TDAH e 121 sem TDAH (Knouse, Rawson & Dunlosky) | Após 1 semana, recordação e reconhecimento **tão altos quanto os controles**, tanto com prática autorregulada quanto forçada até critério (3 acertos); sem IC no resumo | 2020 | https://doi.org/10.1016/j.learninstruc.2020.101330 | [V] | Fazer da recordação ativa o **loop padrão**: tentar → verificar → repetir até critério (ex.: 3 acertos), não apenas “reler”. |
| **Pares de palavras: recordação ativa supera reestudo e o benefício não é moderado pelo TDAH; medicação importa.** | 36 com TDAH e 36 controles, universitários (Minear et al.); 58% do grupo TDAH medicado | Recordação ativa > reestudo em todos; status TDAH **não moderou**; não medicados foram piores na codificação e no teste final; medicados não diferiram dos controles | 2023 | https://doi.org/10.3389/fpsyg.2023.1186566 | [V] | Não condicionar o acesso à técnica a “estar medicado”; em não medicados, reforçar **codificação inicial** (explicação, exemplos, pistas) antes da recordação. |
| **Textos em prosa: recordação livre não superou reestudo; recordar o texto inteiro foi melhor que recordar seção por seção.** | 36 com TDAH e 36 controles, universitários (Stern & Halamish) | Na prova critério (2 dias), texto inteiro > seção; **nenhuma** das condições de recordação superou reestudo; evocado mais desordenado no TDAH; sem IC no resumo | 2023 | https://doi.org/10.3389/fpsyg.2023.1301726 | [V] | Para textos, **não** fatiar a recordação em seções isoladas nem esperar que a recordação livre sozinha corrija; usar recordação do texto inteiro com **andaimes de organização** (mapa, tópicos, ordem). |
| **Benefício do teste pode ser atenuado em prosa quando a recordação inicial é fraca.** | Universitários com e sem TDAH; n não consta no resumo (texto completo pago) (Dudukovic et al.) | Pessoas sem TDAH mostraram benefício do teste sobre não testar (mas **não** significativo sobre reestudo); com TDAH **não** tiveram vantagem sobre reestudo ou distrator; explicado em parte por menor recordação inicial | 2015 | https://doi.org/10.1080/09658211.2014.977921 | [V] para o achado; [U] para n | Garantir **sucesso inicial** (estudar o suficiente, pistas, feedback) antes de exigir recordação livre de textos longos; oferecer recordação guiada. |
| **Adultos com TDAH usam menos autoteste, e autoteste se associa a melhor memória.** | 34 adultos com TDAH e 34 controles (Knouse, Anastopoulos & Dunlosky) — estudo observacional de aprendizagem autorregulada | TDAH recordou menos palavras e usou menos autoteste; autoteste associado a melhor recordação e explicou grande parte da diferença entre grupos | 2012 | https://doi.org/10.1177/1087054711417231 | [V] (correlacional) | O tutor deve **instalar** o autoteste, porque o aluno pode não escolhê-lo sozinho; tornar o botão “testar-me” o caminho padrão. |

**Síntese de retrieval:** é a técnica com melhor apoio em TDAH, mas o efeito depende do material e do sucesso inicial. **Definições/fatos com critério e feedback:** funciona bem. **Prosa com recordação livre:** fraco ou nulo sem andaimes. Isso é uma regra de design, não uma contradição a esconder.

### 2.2 Prática espaçada (spacing)

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **O intervalo entre práticas deve crescer com o intervalo até a prova.** | Metanálise de 839 avaliações em 317 experimentos (184 artigos), amostras neurotípicas (Cepeda et al.) | Efeito de espaçamento robusto; ISI ótimo aumenta com o intervalo de retenção (sem IC no resumo) | 2006 | https://doi.org/10.1037/0033-2909.132.3.354 | [V] em neurotípicos; **[U] em TDAH** | Agendar revisões espaçadas (ex.: 1 dia, 3 dias, 7 dias, 14 dias) em vez de concentrar; **testar** a dose em TDAH. |
| **Não localizei ensaio em TDAH que isole espaçamento.** | Buscas Europe PMC: `ABSTRACT:"spacing effect" AND (ADHD OR "attention-deficit")` = 0; `ABSTRACT:"spaced learning"...` = 0; `spaced retrieval` = 0 relevante | — | 2026-12-23 | Consultas registradas no recibo de cobertura | [U] | Não anunciar “espaçamento comprovado para TDAH”; implementar como hipótese de baixo custo e medir retenção. |

### 2.3 Exemplos resolvidos (worked examples) e fading

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Exemplos resolvidos podem superar prompts de pergunta e ajudar mais quem tem pouco conhecimento prévio; depois devem ser retirados gradualmente.** | 68 alunos do 4º ano, quase-experimento (Xu et al., 2026); revisão clássica de Atkinson et al. (2000) | Exemplos resolvidos foram significativamente melhores que question prompts em argumentação científica, com menor carga extrínseca e maior ajuda a baixo conhecimento prévio (sem IC no resumo); fading recomendado | 2026; 2000 | https://doi.org/10.3390/bs16030335 ; https://doi.org/10.3102/00346543070002181 | [V] em neurotípicos (quase-experimento); **[U] em TDAH** | Para conteúdo novo, mostrar **um exemplo resolvido passo a passo** e depois um quase-exemplo com lacunas; não começar por problema aberto. |
| **Não localizei ECR em TDAH que isole exemplos resolvidos.** | Europe PMC: `ABSTRACT:"worked examples" AND (ADHD OR ...)` = 5 hits, nenhum relevante | — | 2026-12-23 | Consultas registradas no recibo de cobertura | [U] | Tratar como **aposta instrucional bem fundamentada**, não como técnica validada em TDAH. |

### 2.4 Segmentação, chunking e duração da sessão

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Diretriz reforça períodos mais curtos de foco com pausas de movimento e redução de distrações.** | Diretriz NICE NG87 (atualizada em 2026-11-24), “environmental modifications” | Recomendação qualitativa, sem tamanho de efeito | 2018/2026 | https://www.nice.org.uk/guidance/ng87/chapter/Recommendations | [V] diretriz; [E] para dose | Sessões curtas com pausas opcionais e “cartão de pausa”; **não** fixar um número (ex.: 8 ou 10 min) como se fosse evidência. |
| **Não localizei ECR em TDAH que compare segmentar vs não segmentar conteúdo.** | Europe PMC: `"segmenting principle" AND ...` = 2 hits, nenhum ECR em TDAH | — | 2026-12-23 | Consultas no recibo de cobertura | [U] | Dividir em etapas com objetivo e resumo visíveis; medir em A/B qual duração reduz abandono sem reduzir retenção. |
| **Em recordação de texto, seção por seção foi pior que texto inteiro.** | Ver Stern & Halamish (2023), 36+36 | Ver §2.1 | 2023 | https://doi.org/10.3389/fpsyg.2023.1301726 | [V] | “Chunk” para **apresentar**, mas pedir recordação do **todo organizado**, não de fragmentos isolados. |

### 2.5 Feedback imediato vs atrasado

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Feedback imediato piorou aprendizagem probabilística em adultos com TDAH; atrasado normalizou.** | 26 adultos com TDAH e 28 controles, universitários (Gabay et al.) | TDAH comparável a controles com feedback atrasado; desempenho diminuído no feedback imediato; gravidade dos sintomas correlacionada negativamente com aprender com feedback imediato | 2018 | https://doi.org/10.1038/s41598-018-33551-3 | [V] (um experimento de laboratório) | Não dar correção instantânea a cada tentativa; **pausar brevemente** (ex.: pedir justificativa ou uma segunda tentativa) e então dar feedback específico. |

**Ressalva:** o achado é em aprendizagem probabilística (associações estímulo–resultado), não em tutoria declarativa. A regra deve ser testada no produto: “feedback após tentativa + breve atraso” vs “feedback imediato”.

### 2.6 Recompensa, reforço e gamificação

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Incentivo motivacional alto normalizou a desativação da DMN em crianças com TDAH.** | 18 crianças com TDAH responsivas a metilfenidato e 18 controles pareados (Liddle et al.) | Com incentivo baixo, DMN atenuada; com incentivo alto, diferença com controles desapareceu | 2011 | https://doi.org/10.1111/j.1469-7610.2010.02333.x | [V] | Tornar o “porquê agora” saliente e próximo: pontos, progresso, desafio curto, recompensa logo após o esforço. |
| **Reforço em sala reduz comportamento off-task; efeitos maiores para consequências e autorregulação.** | 24 estudos within-subject + 76 single-subject (Gaastra et al.) | WSD MSMD **0,92**; SSD **3,08**; consequência WSD **1,82**; autorregulação SSD **3,61** | 2016 | https://doi.org/10.1371/journal.pone.0148841 | [V] com limitações de desenho | Reforçar **completar a tentativa** com elogio específico/feedback imediato; não punir erro. |
| **Jogos digitais adaptativos melhoram atenção objetiva e desatenção relatada pelos pais, mas não por professor/clínico.** | 11 ensaios randomizados/quase-randomizados, 905 crianças de 6–13 anos (Allahim et al., 2026) | Atenção objetiva **g=0,29** (IC 0,08–0,51); WM **g=0,31** (0,00–0,62; limítrofe); desatenção por pais **g=-0,47** (-0,74 a -0,21); professor/clínico n.s. | 2026 | https://doi.org/10.1007/s10578-026-02144-x | [V] | Usar jogos/gamificação como **camada de engajamento**; medir aprendizagem diretamente, não assumir que o jogo “treina o cérebro”. |
| **Intervenções digitais reduzem sintomas em média pequena.** | 25 ECRs, 1.780 participantes (Liu et al.) | Sintomas totais **SMD=-0,33** (-0,51 a -0,16); desatenção -0,31; hiperatividade/impulsividade -0,15 | 2024 | https://doi.org/10.1016/j.jad.2024.08.156 | [V] | Digital ajuda a **entregar e lembrar**, mas o efeito clínico é pequeno; não é substituto de instrução. |

### 2.7 Intenções de implementação (planos “se-então”)

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Planos se-então melhoram autorregulação em crianças; efeito maior em crianças com TDAH/maior probabilidade de TDAH.** | 52 tamanhos de efeito, 42 estudos, N=12.957, idade média 10,67 anos (Breitwieser & Reinelt, 2026) | Global **g=0,31** (IC 0,21–0,41); I²=65,2%; subgrupo TDAH/alta probabilidade **g=0,55** (média dos efeitos); mais forte em crianças menores | 2026 | https://doi.org/10.1111/bjop.70065 | [V] | No início da sessão, pedir **um plano se-então** para o primeiro obstáculo: “Se eu abrir o chat, então farei 3 perguntas de recordação”; 1–2 planos, não uma lista. |
| **Estudos primários em TDAH: planos se-então melhoraram inibição de resposta em Go/No-Go.** | 2 experimentos com crianças com TDAH (n=30 e n=20, conforme tabela da meta-análise); Gawrilow & Gollwitzer | Melhor inibição na condição plano se-então vs intenção de meta; benefício adicional com medicação | 2008 | https://doi.org/10.1007/s10608-007-9150-1 | [E] (detalhes via metanálise, texto primário não aberto) | Fazer o próprio aluno gerar o “se” e o “então”; oferecer modelos curtos. |

### 2.8 Body doubling

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Body doubling é usado espontaneamente e percebido como útil, mas sem ECR.** | Survey com 220 participantes neurodivergentes, 139 com TDAH (Eagle et al.) | 186 relataram estar “um pouco mais” ou “mais” propensos a concluir tarefas com outra pessoa presente; 108 relataram “mais propensos”; autorrelato, sem controle | 2024 | https://doi.org/10.1145/3689648 | [E]/[U] | Oferecer **modo opcional** “sessão de estudo junto” (humano ou presença do tutor); apresentar como preferência/adesão, não como método de aprendizagem comprovado. |

### 2.9 Pausas e Pomodoro

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Estratégias de sala (prompting, automonitoramento, pausas, propriocepção) mudaram engajamento; alunos preferiram pausas e propriocepção, mas acharam prompting/automonitoramento úteis.** | 15 alunos do 6º/7º ano com TDAH, randomização diária entre 4 condições (Harrison et al.) | “Grandes diferenças estatisticamente significativas” (sem ES no resumo); validade social positiva | 2022 | https://doi.org/10.1177/10870547221081108 | [V] (piloto pequeno) | Dar **pausas acessíveis** e combinar com prompting/automonitoramento; não oferecer só pausa. |
| **Pausas sistemáticas (Pomodoro 24/6 ou 12/3) tiveram benefício de humor/eficiência vs pausas autorreguladas em universitários neurotípicos.** | 87 estudantes de graduação/pós (Holanda): 25 Pomodoro, 27 pausa curta sistemática, 35 autorregulada (Biwer et al.) | Sem diferença em esforço mental ou conclusão da tarefa; sessões mais longas e mais fadiga/desatenção no grupo autorregulado | 2023 | https://doi.org/10.1111/bjep.12593 | [V] em neurotípicos; **[U] em TDAH** | Oferecer **pausas pré-definidas opcionais** (ex.: 24/6 ou 12/3) e permitir que o aluno ajuste; não vender Pomodoro como “método validado para TDAH”. |
| **Não localizei ECR de Pomodoro em TDAH com desfecho de aprendizagem.** | Europe PMC: `ABSTRACT:"Pomodoro" AND (ADHD...)` = 0; OpenAlex achou estudo de usabilidade (Smart-Pomodoro, 2025; avaliação de pais) e artigo em revista de baixa qualidade (Think India Journal, 2025) | — | 2026-12-23 | Consultas no recibo de cobertura | [U] | Medir em teste interno: pausa fixa vs autorregulada vs sem pausa. |

### 2.10 Movimento, fidgeting e atividade física

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Mais atividade motora previu melhor WM em meninos com TDAH (e pior em TD).** | 29 meninos com TDAH e 23 TD, 8–12 anos (Sarver et al.) | Atividade mais alta → melhor WM no TDAH, mas não normalizada; em TD, um pouco pior | 2015 | https://doi.org/10.1007/s10802-015-0011-1 | [V] | Permitir movimento/fidget durante trabalho independente; não exigir imobilidade como condição de aprendizagem. |
| **Hiperatividade é maior sob alta carga cognitiva; não é “ubíqua”.** | 63 estudos de actigrafia (Kofler et al.) | Atividade elevada **d=0,86**; alta carga **d=1,14** vs baixa **0,36**; em sala **0,50** | 2016 | https://doi.org/10.1016/j.cpr.2016.04.004 | [V] | Oferecer movimento **antes/depois** de tarefas exigentes; interpretar agitação como sinal de carga, não só de oposição. |
| **Fidget spinner aumentou on-task em 3 crianças, mas evidência é mista.** | 3 alunos do 2º ano com TDAH, múltiplas linhas de base (Aspiranti & Hulac); estudos citados por Driesen et al. (2023): 3 negativos, 1 positivo | Aumento imediato e sustentado de on-task nos 3; sem grupo controle | 2022; 2023 | https://doi.org/10.1007/s40617-021-00588-2 ; https://doi.org/10.1016/j.cedpsych.2023.102214 | [V] para o estudo pequeno; [E] para o balanço | Não proibir fidget, mas **não prescrever** spinner como regra; o melhor é movimento escolhido pelo aluno. |
| **Exercício crônico melhora sintomas e EF em crianças/adolescentes com TDAH.** | 22 ECRs, 6–18 anos (Huang et al., 2023) | Sintomas **SMD=-0,39** (-0,64 a -0,14); EF **-0,68** (-0,91 a -0,45); closed-skill -0,83; open-skill n.s. | 2023 | https://doi.org/10.1542/peds.2022-057745 | [V] | Sugerir pausa ativa/atividade física regular como **adjuvante**; não como “truque” dentro da lição. |

### 2.11 Escolha e autonomia

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Escolha aumenta motivação intrínseca, esforço e desempenho em amostras neurotípicas.** | Metanálise de 41 estudos, crianças e adultos (Patall et al.) | Efeitos positivos em motivação intrínseca, esforço, desempenho e competência percebida; mais forte com 2–4 escolhas sucessivas e sem recompensa depois | 2008 | https://doi.org/10.1037/0033-2909.134.2.270 | [V] em neurotípicos; **[U] em TDAH** | Oferecer 2–4 escolhas reais (ordem, exemplo, pacing, formato de resposta), sem sobrecarga de opções. |
| **Não localizei ECR de escolha/autonomia com desfecho de aprendizagem em TDAH.** | Busca Europe PMC/OpenAlex não retornou ensaio direto | — | 2026-12-23 | Consultas no recibo de cobertura | [E]/[U] | Implementar como padrão barato e testar preferência × desempenho. |

### 2.12 Interesse

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Não localizei ECR robusto em TDAH mostrando que “interesse” melhora aprendizagem.** | Dados de hyperfocus mostram que interesse pode capturar atenção (Hupfeld 2019; Groen 2020), mas não que isso gere retenção; nenhum ensaio instrucional direto localizado | — | 2026-12-23 | Consultas no recibo de cobertura | [U] | Oferecer ganchos de interesse e escolha de contexto; **medir retenção**; não confundir “ficou vidrado” com “aprendeu”. |

### 2.13 Apresentação multimodal

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Estilo de aprendizagem “visual/auditivo” não deve ser usado para casar instrução.** | Metanálise de 21 estudos, 101 efeitos, 1.712 participantes (Clinton-Lisell & Litzinger); Pashler et al. (2008) | g global **0,31** (0,05–0,57), mas **só 26%** das medidas mostraram o padrão de cruzamento que sustenta a hipótese; estudos de baixa qualidade; “pequeno e infrequente demais para adoção” | 2024; 2008 | https://doi.org/10.3389/fpsyg.2024.1428732 ; https://doi.org/10.1111/j.1539-6053.2009.01038.x | [V] | Não perguntar “você é visual ou auditivo?” para decidir formato; usar **concisão + exemplo + prática** para todos. |
| **Não localizei ECR em TDAH testando princípio de modalidade/segmentação.** | Europe PMC/OpenAlex não retornaram experimento direto | — | 2026-12-23 | Consultas no recibo de cobertura | [U] em TDAH; [V] em neurotípicos (teoria de carga cognitiva) | Usar narração curta + diagrama simples, evitar texto redundante na tela e “seductive details”; testar com usuários. |

### 2.14 Automonitoramento

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Automonitoramento + metas melhorou sintomas, comportamento acadêmico, GPA e metas em universitários com TDAH.** | 53 recrutados, 41 concluíram; SM+ (n=22: estudo+metas+automonitoramento) vs SM- (n=19: estudo+metas) (Scheithauer & Kelley) | Melhoras significativas só no SM+ em sintomas de TDAH, comportamento acadêmico, GPA e atingimento de metas; sem IC no resumo | 2017 | https://doi.org/10.1177/1087054714553050 | [V] (pequeno, autorrelato) | Fazer o aluno registrar **se fez o plano** (não “se foi bom”); revisar o registro em voz neutra e ajustar o plano. |
| **Automonitoramento aumentou on-task e precisão de ortografia em 3 alunos com TDAH.** | 3 alunos do 5º ano, múltiplas linhas de base (Rafferty et al.) | Aumento de on-task e ortografia; on-task comparável a pares | 2011 | https://doi.org/10.1007/bf03391773 | [V] (n=3) | Check-ins curtos (“ainda na tarefa?”) com registro simples; não transformar em vigilância. |

### 2.15 TCC e treino de habilidades organizacionais (OST)

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **OST melhora habilidades organizacionais e tem efeito menor em desatenção e notas.** | 12 ECRs, 1.054 crianças (576 tratamento/478 controle) (Bikic et al.) | Organização por professor **g=0,54** (0,17–0,91); por pais **0,83** (0,32–1,34); desatenção professor **0,26** (0,01–0,52), pais **0,56** (0,38–0,74); desempenho acadêmico professor **0,33** (0,14–0,51); GPA **0,29** (0,07–0,51) | 2017 | https://doi.org/10.1016/j.cpr.2016.12.004 | [V] | Ensinar explicitamente a planejar, estimar tempo, organizar materiais e revisar; o tutor deve ter **módulo de método**, não só conteúdo. |
| **TCC para adultos com TDAH melhora sintomas vs espera e vs controle ativo.** | 9 ECRs (Young et al.) | vs lista de espera **SMD=0,76** (0,21–1,31); vs controle ativo **0,43** (0,14–0,71) | 2020 | https://doi.org/10.1177/1087054716664413 | [V] | Incorporar elementos de TCC (resolução de problemas, planejamento, monitoramento) em vez de apenas motivar. |
| **TCC melhora funcionamento global, sobretudo ocupacional; efeito acadêmico limitado.** | 70 estudos, 5.152 adultos, 38 ECRs (López-Pinar et al., 2026) | Funcionamento global **SMD=0,47** no pós e **0,67** no seguimento; QoL menor e não significativa no seguimento; acadêmico limitado | 2026 | https://doi.org/10.1016/j.brat.2026.105026 | [V] | Focar em **funcionamento** (rotina, tempo, organização) e não prometer melhora de notas. |
| **OST adicionada ao tratamento convencional melhorou função executiva, atenção e desempenho em atenção.** | 70 crianças randomizadas, 66 concluíram (34 OST, 32 convencional) (Huang et al., 2025) | BRIEF total normal: 79,4% vs 37,5%; melhor SNAP-IV atenção e IVA-CPT | 2025 | https://doi.org/10.1177/10870547241289848 | [V] | Combinar OST com o tutor; revisar semanalmente a organização do plano de estudo. |
| **Efeitos psicológicos caem com avaliador provavelmente cego.** | 54 ECRs (Sonuga-Barke et al.) | Avaliador mais próximo: SMD 0,40–0,64; **provavelmente cego: não significativo** para treinos psicológicos | 2013 | https://doi.org/10.1176/appi.ajp.2012.12070991 | [V] | Não confiar só em “me sinto melhor”; incluir **medida objetiva de aprendizagem** e, se possível, avaliação cega. |

### 2.16 Intervenções digitais e tutoria por IA

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Intervenções digitais têm efeito pequeno em sintomas de TDAH.** | 25 ECRs, 1.780 participantes (Liu et al.) | Sintomas totais **SMD=-0,33** (-0,51 a -0,16) | 2024 | https://doi.org/10.1016/j.jad.2024.08.156 | [V] | Usar o app para estrutura, prática e lembretes; **não** vender como tratamento. |
| **Chatbot de psicoeducação foi equivalente a app de psicoeducação; ambos melhoraram sintomas, sem diferença entre grupos.** | 40 adultos randomizados (17 por grupo concluíram) (Selaskowski et al.) | Sintomas observados e autorrelatados caíram dos dois lados (observador: -6,18, IC -8,06 a -4,29); sem interação grupo × tempo; sem eventos adversos | 2023 | https://doi.org/10.1192/bjo.2023.573 | [V] | O chatbot pode **entregar conteúdo estruturado**; não esperar ganho extra só por ser “conversacional”. |
| **Não localizei ECR de tutoria por LLM/Gemini em TDAH.** | Europe PMC: `(TITLE:"chatbot" OR TITLE:"large language model" OR TITLE:"artificial intelligence" OR TITLE:"conversational agent") AND (TITLE:"ADHD" OR TITLE:"attention-deficit")` = 36 (maioria diagnóstico/viabilidade); `TITLE:"intelligent tutoring" AND (TITLE:"ADHD" OR TITLE:"attention-deficit")` = 0 | — | 2026-12-23 | Consultas no recibo de cobertura | [U] | O produto é inovador no formato; **validar internamente** com medidas de aprendizagem. |

### 2.17 Medicação melhora comportamento em sala, mas não garantiu aprender mais conteúdo

| Achado | População e n | Efeito | Ano | DOI/URL | Rótulo | Design rule |
|---|---|---|---|---|---|---|
| **Metilfenidato melhorou produtividade e comportamento em sala, sem efeito detectável na aprendizagem do conteúdo.** | 173 crianças de 7–12 anos, crossover AB/BA triplo-cego (Pelham et al.) | Efeitos grandes em produtividade de seatwork e comportamento todos os dias; **sem diferença** na aquisição de conteúdo de ciências/história/vocabulário | 2022 | https://doi.org/10.1037/ccp0000725 | [V] | Não assumir “medicado = pronto para aprender”; manter instrução de qualidade e não atribuir falha de aprendizagem à falta de medicação. |

---

## 3. Alegações populares que falham ou não têm apoio

| Alegação popular | O que a evidência mostra | Ano / DOI ou URL | Rótulo | Design rule / o que não fazer |
|---|---|---|---|---|
| **“Cada aluno aprende melhor no seu estilo (visual, auditivo, etc.).”** | Hipótese de casamento tem efeito global pequeno e só 26% das medidas mostram o padrão de cruzamento; qualidade baixa; “pequeno e infrequente demais para adoção” | 2024, https://doi.org/10.3389/fpsyg.2024.1428732 ; 2008, https://doi.org/10.1111/j.1539-6053.2009.01038.x | [V] | Não usar teste de estilo; oferecer instrução concisa e prática para todos. |
| **“Dopamine detox/reset cura TDAH ou melhora foco.”** | Nenhum ensaio em TDAH localizado; consulta Europe PMC `"dopamine detox"` = 1 hit, revisão geral não específica; sem base fisiológica para “detox” | 2026-12-23, consulta no recibo de cobertura | [U] | Não oferecer como tratamento nem como explicação; focar em sono, movimento, ambiente e recompensa próxima. |
| **“A atenção humana caiu para 8 segundos.”** | Relatório de marketing da Microsoft Canadá (2015), citando o site Statistic Brain; nenhum estudo primário localizado. Revisão de Bradbury (2016): dados primários **não** sustentam limite de 10–15 min; maior variabilidade vem do professor | 2016, https://doi.org/10.1152/advan.00109.2016 | [U] para o número; [V] para a ausência de suporte | Não construir timer rígido de “8 segundos” ou “10 minutos”; variar a tarefa e observar. |
| **“Hyperfocus é um superpoder do TDAH; basta encontrar a paixão.”** | Autorrelato maior em mais sintomas, mas sem diferença em comparação pareada; menos em contextos educacionais no TDAH; constructo sem consenso | 2019–2021, DOIs na §1 | [E]/[U] | Não prometer hyperfocus; usar sessões com limite, check de tempo e pausa. |
| **“Treinamento cerebral (memória de trabalho) melhora notas e sintomas.”** | Treino de memória de curto prazo d=0,63, mas transferência distante cognitiva d=0,14 (n.s.) e comportamento/notas n.s. (Rapport 2013); ECRs: WM melhora com SMD 0,38–0,49, mas acadêmicos n.s. e sintomas totais pequenos/nulos (Westwood 2023) | 2013, https://doi.org/10.1016/j.cpr.2013.08.005 ; 2023, https://doi.org/10.1038/s41380-023-02000-7 ; 2015, https://doi.org/10.1016/j.jaac.2014.12.010 | [V] | Não substituir instrução por treino cognitivo; no máximo, prática de WM como atividade, sem prometer transferência. |
| **“Gamificação = mais aprendizagem.”** | Jogos adaptativos melhoram atenção objetiva g=0,29 e desatenção por pais, mas não por professor/clínico; efeitos não equivalem a aprendizagem; muitos estudos incluem treino cognitivo | 2026, https://doi.org/10.1007/s10578-026-02144-x | [V]/[E] | Gamificar adesão, não “entrega de aprendizagem”; medir retenção. |
| **“Feedback instantâneo sempre acelera.”** | Feedback imediato piorou aprendizagem probabilística em adultos com TDAH; atrasado normalizou | 2018, https://doi.org/10.1038/s41598-018-33551-3 | [V] (lab) | Não fazer correção instantânea a cada clique; atrasar brevemente e pedir tentativa/justificativa. |
| **“Pomodoro é o método com evidência para TDAH.”** | Nenhum ECR de aprendizagem em TDAH localizado; evidência neurotípica de pausas sistemáticas é sobre humor/eficiência, não retenção; estudo em TDAH é de usabilidade | 2023, https://doi.org/10.1111/bjep.12593 | [U] em TDAH | Oferecer como opção; comparar com pausa autorregulada. |

---

## 4. Danos e riscos

| Risco | Evidência | Ano/DOI | Rótulo | Design rule |
|---|---|---|---|---|
| **Vergonha e estigma internalizado** | 104 adultos com TDAH: **23,3%** alto estigma internalizado; **88,5%** antecipam discriminação; **69,3%** percebem estigma público; correlaciona-se com sofrimento, baixa autoestima, prejuízo funcional e pior QoL (Masuch et al.) | 2019, https://doi.org/10.1007/s12402-018-0274-9 | [V] (observacional) | Zero linguagem de culpa (“você é desatento”, “preguiçoso”); normalizar erro; feedback privado e específico; nunca comparar publicamente. |
| **Sobrecarga cognitiva** | Sem ECR em TDAH com “overload” como desfecho; base indireta em WM, carga cognitiva e NICE (períodos curtos + pausas). Não localizado | 2026-12-23 | [E]/[U] | Uma tarefa por vez; no máximo 1 conceito novo por bloco; mostrar onde o aluno está; terminar com uma vitória. |
| **Pressão de notificações** | Nenhum estudo em TDAH localizado; modelo geral de “digital stress” é conceitual; sem dados específicos | 2026-12-23 | [U] | Notificações **opt-in**, agrupadas, silenciosas por padrão; nunca usar “você sumiu” ou “seu amigo está estudando”. |
| **Perda de streak** | Nenhum ECR em TDAH localizado; perda de streak pode punir exatamente quem tem falha de memória prospectiva/rotina | 2026-12-23 | [U] | Sem streaks punitivos; mostrar “melhor sequência” e “recomeçar”; congelar/restaurar de graça; comemorar retorno, não culpar ausência. |
| **Explorar hyperfocus** | Dados de autorrelato mostram hiperfoco, mas sem evidência de que seja benéfico ou sustentável; pode haver negligência de tempo, sono e alimentação | 2019–2020, DOIs na §1 | [E]/[U] | Limite máximo de sessão, check de tempo, lembrete de pausa/sono; não criar mecânicas de “imersão infinita”. |
| **Aprendizagem dependente do tutor** | Sem evidência direta; o risco é teórico (andaimes que nunca são retirados) | — | [U] | Fading planejado: exemplo → quase-exemplo → prática independente; o aluno deve produzir a resposta, não o tutor. |

---

## 5. Top 12 design rules — ranqueadas por força de evidência

| # | Regra de design | Base de evidência | Força / rótulo | Custo de implementação |
|---|---|---|---|---|
| 1 | **Recordação ativa como loop padrão, até critério (ex.: 3 acertos), com feedback.** Para fatos/definições, é a técnica mais bem sustentada em TDAH. | Knouse 2020 (58+121); Minear 2023 (36+36); Stern 2023 (36+36); Dudukovic 2015 | **[V]** | Baixo |
| 2 | **Toda sessão começa com 1–2 planos “se-então”.** O aluno gera ou escolhe o plano para o primeiro obstáculo. | Breitwieser & Reinelt 2026 (42 estudos; g=0,31; subgrupo TDAH g=0,55); Gawrilow 2008 | **[V]** | Baixo |
| 3 | **Automonitoramento visível:** meta semanal pequena + registro “fiz o plano?” + revisão neutra. | Scheithauer & Kelley 2017 (41); Rafferty 2011 (3); Harrison 2022 (15); Gaastra 2016 | **[V]** (estudos pequenos) | Baixo |
| 4 | **Módulo explícito de organização/tempo:** planejar a sessão, estimar tempo, organizar materiais, revisar. Não é só explicar conteúdo. | Bikic 2017 (12 ECRs, 1.054); López-Pinar 2026 (70 estudos); Huang 2025 (66) | **[V]** | Médio |
| 5 | **Reforço imediato, pequeno e previsível para esforço/completar tentativa**, não só para acerto. | Liddle 2011 (18+18); Gaastra 2016; Plichta & Scheres 2014 | **[V]/[E]** | Baixo |
| 6 | **Blocos curtos + pausas opcionais + movimento permitido.** Não exigir imobilidade; oferecer pausa ativa. | NICE 2026; Sarver 2015 (29+23); Kofler 2016 (63 estudos); Huang 2023 (22 ECRs); Harrison 2022 (15) | **[V]** para movimento/diretriz; **[E]** para duração | Médio |
| 7 | **Cortar carga extrínseca:** uma tarefa por vez, instruções curtas, diagrama simples + narração, remover texto redundante e “seductive details”; **não** casar com “estilo de aprendizagem”. | Pievsky 2018; Clinton-Lisell 2024 (21 estudos); NICE 2026 | **[V]** para WM/estilos; **[E]** para formato | Médio |
| 8 | **Proteger contra vergonha:** sem rótulos de déficit, sem comparação pública, com normalização de erro e feedback privado. | Masuch 2019 (104) | **[V]** (risco); eficácia da regra é inferência | Baixo |
| 9 | **Feedback após tentativa e com breve atraso**, não correção instantânea em cada clique. | Gabay 2018 (26+28) | **[V]** em laboratório; **[E]** para tutoria | Baixo |
| 10 | **Oferecer 2–4 escolhas reais e ganchos de interesse**, ajustando o conteúdo ao contexto do aluno. | Patall 2008 (41 estudos, neurotípicos); NICE 2026 | **[E]** (extrapolado; [U] em TDAH) | Baixo |
| 11 | **Espaçar revisões ao longo de dias e usar exemplos resolvidos com fading** antes de problemas abertos. | Cepeda 2006 (317 experimentos); Xu 2026 (68 alunos; quase-experimento) | **[E]** (forte em neurotípicos; [U] em TDAH) | Médio |
| 12 | **Body doubling opcional** (sessão junto com humano ou presença do tutor), como preferência de adesão. | Eagle 2024 (survey, 220; 139 TDAH) | **[E]/[U]** | Médio |

**Se o orçamento permitir apenas 5 regras:** 1 (recordação até critério), 2 (se-então), 3 (automonitoramento), 6 (blocos/pausas/movimento) e 8 (anti-vergonha). As outras são incrementais ou precisam de validação.

---

## 6. “Não faça” (do not do)

1. **Não** teste e case “estilo de aprendizagem” (visual/auditivo/kinestésico) com o formato; não há apoio para a hipótese de casamento.
2. **Não** use o número “8 segundos de atenção” nem um timer rígido de “10 minutos”; não há estudo primário que sustente isso, e a variabilidade é grande.
3. **Não** venda “dopamine detox”, “reset de dopamina” ou “equilíbrio dopaminérgico” como tratamento ou explicação.
4. **Não** prometa hyperfocus como superpoder nem crie “modo imersão infinita” sem limite de tempo/pausa.
5. **Não** substitua instrução por “treinamento cerebral” nem prometa transferência para notas/comportamento.
6. **Não** dê correção instantânea a cada tentativa como padrão; em TDAH adulto, feedback imediato piorou aprendizagem probabilística.
7. **Não** use streaks punitivos, contadores de perda, rankings públicos ou notificações de culpa.
8. **Não** force imobilidade nem proíba fidget/movimento; também **não** prescreva fidget spinner como se fosse comprovado.
9. **Não** transforme recordação de texto em sabatina seção por seção; texto inteiro com organização foi melhor que seção isolada.
10. **Não** prescreva Pomodoro como “método validado para TDAH” nem duração fixa de bloco como se fosse evidência.
11. **Não** aplique o mesmo “modo TDAH” a todos: heterogeneidade neuropsicológica é a regra, não a exceção.
12. **Não** assuma que medicação resolve aprendizagem: em ECR triplo-cego, metilfenidato melhorou produtividade em sala, mas não a aquisição de conteúdo.
13. **Não** peça ao tutor para diagnosticar, prescrever ou aconselhar medicação; encaminhe para profissional.
14. **Não** meça sucesso só por engajamento/“acho que aprendi”; inclua recordação atrasada e transferência.

---

## 7. Conflitos

- **Retrieval practice:** Knouse 2020 (definições, até critério) e Minear 2023 (pares de palavras) mostram benefício em TDAH semelhante ao de controles; Dudukovic 2015 e Stern 2023 (prosa, recordação livre) mostram benefício ausente ou atenuado, com pior recordação inicial e menor organização no TDAH. **Resolução provisória:** o efeito depende do material e do sucesso inicial; usar recordação com pista/andaime e feedback, não recordação livre de texto longo como primeira tentativa.
- **Feedback imediato:** a prática de ed-tech e a intuição “quanto antes, melhor” conflitam com Gabay 2018 (feedback imediato pior, atrasado normaliza). É um único experimento de laboratório em aprendizagem probabilística; a generalização para tutoria declarativa é incerta.
- **Recompensa/gamificação:** a hipótese de hiporresponsividade a recompensa (Plichta & Scheres 2014) e o efeito de incentivo na DMN (Liddle 2011) sugerem que recompensa próxima ajuda o desempenho; já os ECRs de jogos digitais mostram efeitos pequenos e não cegos (Allahim 2026). Engajamento pode subir sem que a aprendizagem suba.
- **Treino cognitivo:** efeitos de near transfer (WM) são consistentes, mas far transfer é nulo ou mínimo; materiais comerciais prometem mais do que Westwood 2023, Cortese 2015 e Rapport 2013 sustentam.
- **Hyperfocus:** Hupfeld 2019 (mais autorrelato com mais sintomas) vs Groen 2020 (sem diferença em comparação pareada; menos em situações educacionais). O constructo não tem definição consensual (Ashinoff & Abu-Akel 2021).
- **TCC/psicossociais:** metanálises recentes (Young 2020; López-Pinar 2026) mostram efeitos em sintomas/funcionamento, mas muitos desfechos são não cegos; Sonuga-Barke 2013 mostra atenuação a n.s. com avaliador provavelmente cego. Funcionamento melhora mais que sintomas ou notas.
- **DMN:** modelos iniciais de “falha em desligar” são simplificados por metanálises que mostram hipoconectividade core e hiperconectividade dmPFC; o sinal depende da idade, medicação e método.
- **Heterogeneidade:** EF e WM mostram efeitos médios em grupo, mas subgrupos (van Hulst 2015) e a não universalidade (Willcutt 2005) impedem um “perfil TDAH” único.
- **Fidgeting:** Sarver 2015 (movimento compensa WM em TDAH) vs evidência mista de fidget spinners (3 crianças positivas; estudos maiores negativos). Movimento geral ≠ objeto específico.

---

## 8. Desconhecidos / o que não foi verificado

- **Sem ECR em TDAH localizado** para: espaçamento, exemplos resolvidos, segmentação/chunking, escolha/autonomia, interesse, apresentação multimodal, Pomodoro com desfecho de aprendizagem. O que existe é evidência neurotípica e/ou diretriz; a transferência é [U].
- **Sem ECR de tutoria por LLM/Gemini** em TDAH; apenas chatbot de psicoeducação (Selaskowski 2023) e apps/jogos.
- **Sem evidência em TDAH** sobre notificações, perda de streak, sobrecarga cognitiva como desfecho medido; as regras são precauções baseadas em risco/teoria, não eficácia testada.
- **Body doubling:** somente survey de autorrelato; sem ensaio controlado; tamanho de efeito desconhecido.
- **Número “8 segundos” e “dopamine detox”:** não há estudo primário; a negação é baseada em ausência de evidência localizada, não em um ECR que os refute diretamente.
- **Dose ótima** de bloco/pausa, intervalo de espaçamento, número de itens de recordação e duração de sessão para TDAH: desconhecida.
- **Moderadores pouco testados:** adolescentes vs adultos, medicado vs não medicado, TDAH+autismo/dislexia/ansiedade, diferenças de sexo/gênero. Minear 2023 sugere que status medicamentoso importa; a maioria dos estudos não estratifica.
- **Retenção a longo prazo** (> 1 semana/6 meses) e transferência para notas/vestibular/trabalho: pouco estudada; Westwood 2023 encontrou alguns efeitos de WM a ~6 meses, mas com poucos ensaios.
- **Cochrane, PsycINFO, ERIC e literatura cinzenta** não foram consultados diretamente; buscas foram em inglês, via Europe PMC/OpenAlex/Crossref + web search. Pode haver ECR em revista de educação não indexado no PubMed/Europe PMC.

---

## 9. Coverage receipt (Fathom — 6 entradas)

1. **Primer:** disparadores de ignorância acionados (taxonomia de mecanismos de TDAH e de intervenções instrucionais; nomes de instrumentos e fontes primárias não estavam completos). Fontes de orientação: NICE NG87 (atualizada 2026-11-24), Pievsky & McGrath 2018 (revisão de 34 metanálises), títulos/achados de buscas exploratórias. Atributos extraídos: efeito em recordação/retenção, sintomas por avaliador cego vs não cego, transferência, população, n, IC, custo/atrito. Vocabulário e nomes latentes listados na §0.2. Permaneceu desconhecido: eficácia direta em TDAH de espaçamento, exemplos resolvidos, segmentação, escolha, interesse, multimodal, Pomodoro e body doubling; dose ideal.
2. **Canais e candidatos novos:** autoridade/diretriz (NICE; metanálises/revisões via Europe PMC) → famílias de mecanismos e 12 famílias de técnicas; propriedade-primeiro em Europe PMC → **6 famílias novas**: automonitoramento, treino de habilidades organizacionais, intenções de implementação, segmentação de eventos, chatbot de psicoeducação, jogos digitais cognitivos adaptativos; relação/hop → **6 promovidos**: Minear 2023, Westwood 2023, López-Pinar 2026, Shi 2026, Breitwieser & Reinelt 2026, Huang 2025 (OST); comunidade/web (fóruns, ADDitude, CHADD, páginas clínicas; usados só para nominar) → body doubling, fidget spinners, Pomodoro, estilos de aprendizagem, “dopamine detox”, “8 segundos”, hyperfocus. Nenhum candidato da comunidade decidiu ranking.
3. **Instrumentos encontrados → uso:** Europe PMC REST API = índice principal (buscas enumeradas + abstracts/full text XML); OpenAlex = segundo índice (buscas em título/resumo; achados novos: Knouse 2020, Dudukovic 2015, Smart-Pomodoro 2025); Crossref = confirmação de DOI/metadados e consultas bibliográficas; NICE = diretriz. Limites: sem acesso a Cochrane/PsycINFO/ERIC; nenhuma meta-análise própria, GRADE próprio ou dados individuais; alguns textos completos pagos (Dudukovic 2015, Knouse 2020 — resumo via Semantic Scholar, não o PDF).
4. **Consultas enumeradas por índice (re-executáveis):**
   - Europe PMC REST (`https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=<Q>&format=json&resultType=core&sort=CITED%20desc&pageSize=6`), consultas e totais: `TITLE:"working memory" AND TITLE:"ADHD" AND (TITLE:"meta-analysis" OR TITLE:"review")` → 7; `TITLE:"time perception" AND TITLE:"ADHD" AND (TITLE:"meta-analysis" OR TITLE:"review")` → 3; `TITLE:"hyperfocus" AND (ADHD OR "attention-deficit")` → 23; `TITLE:"learning styles" AND (TITLE:"evidence" OR TITLE:"meta-analysis" OR TITLE:"matching")` → 11; `TITLE:"attention span" AND (TITLE:"lecture*" OR TITLE:"8 seconds" OR TITLE:"myth")` → 1; `ABSTRACT:"retrieval practice" AND (ADHD OR "attention-deficit")` → 14; `ABSTRACT:"spacing effect" AND (ADHD OR "attention-deficit")` → 0; `ABSTRACT:"spaced learning" AND (ADHD OR "attention-deficit")` → 0; `ABSTRACT:"worked examples" AND (ADHD OR "attention-deficit")` → 5 (nenhum ECR em TDAH); `"segmenting principle" AND (ADHD OR "attention-deficit")` → 2 (nenhum ECR em TDAH); `ABSTRACT:"immediate feedback" AND (ADHD OR "attention-deficit")` → 19; `ABSTRACT:"body doubling" AND (ADHD OR "attention-deficit")` → 0; `ABSTRACT:"Pomodoro" AND (ADHD OR "attention-deficit")` → 0; `TITLE:"implementation intentions" AND (ADHD OR "attention-deficit")` → 6; `TITLE:"organizational skills" AND (TITLE:"ADHD" OR TITLE:"attention-deficit") AND (TITLE:"meta-analysis" OR TITLE:"randomized" OR TITLE:"trial")` → 4; `TITLE:"self-monitoring" AND (TITLE:"ADHD" OR TITLE:"attention-deficit")` → 5; `TITLE:"cognitive behavioral therapy" AND TITLE:"ADHD" AND TITLE:"meta-analysis"` → 5; `TITLE:"digital" AND TITLE:"ADHD" AND TITLE:"meta-analysis"` → 3; `TITLE:"gamification" AND (TITLE:"ADHD" OR TITLE:"attention-deficit")` → 1; `TITLE:"fidgeting" AND (TITLE:"ADHD" OR TITLE:"attention-deficit")` → 3; `TITLE:"short breaks" OR TITLE:"microbreaks" AND (TITLE:"ADHD" OR TITLE:"attention")` → 0; `(TITLE:"chatbot" OR TITLE:"large language model" OR TITLE:"artificial intelligence" OR TITLE:"conversational agent") AND (TITLE:"ADHD" OR TITLE:"attention-deficit")` → 36; `TITLE:"intelligent tutoring" AND (TITLE:"ADHD" OR TITLE:"attention-deficit")` → 0. Resultados nomeados: Knouse 2020 (via OpenAlex, não Europe PMC), Minear 2023, Stern 2023, Dudukovic 2015, Gabay 2018; ver §2.
   - OpenAlex (`https://api.openalex.org/works?filter=title_and_abstract.search:<Q>&per-page=5&sort=cited_by_count:desc`): `ADHD retrieval practice` → 28 (top: Knouse 2020, Dudukovic 2015); `ADHD Pomodoro` → 11 (Smart-Pomodoro 2025; Think India Journal 2025); `ADHD spacing learning` → 5 (nenhum ECR em TDAH); `ADHD worked examples` → 710 (ruído; nenhum ECR em TDAH); `ADHD body doubling` → 165 (ruído; nenhum ECR); `ADHD choice autonomy learning` → 19 (nenhum ECR em TDAH); `ADHD interest learning` → 624 (ruído; nenhum ECR em TDAH). A busca OpenAlex é sensível a termos e trouxe ruído; totais não são contagens de elegíveis.
   - Crossref (`https://api.crossref.org/works?query.bibliographic=<Q>&rows=5`): consultas de confirmação para Atkinson 2000, Cepeda 2006, Patall 2008, Driesen 2023; alguns pedidos retornaram HTTP 429 e não foram usados como enumeração.
   - Web search (sem contagem): `ADHD retrieval practice testing effect`, `ADHD spacing effect`, `ADHD worked examples`, `ADHD body doubling`, `Gawrilow implementation intentions`, `fidgeting ADHD Sarver`, `physical activity breaks ADHD`, `gamified reinforcement ADHD`, `ADHD choice autonomy`, `ADHD interest-based learning`, `ADHD multimodal instruction`, `"8 seconds" attention span Microsoft`, `Knouse 2020 retrieval practice`, `Dudukovic 2015` — usados para nominação/checagem; achados relevantes foram verificados em DOI/abstract.
5. **Hops de relação e catálogo:** a partir de Stern & Halamish 2023 → Knouse 2020 e Dudukovic 2015 (promovidos; Knouse e Dudukovic ampliaram a §2.1); Pievsky 2018 → Sutcubasi 2020 e Shi 2026 (promovidos para §1); Cortese 2015 → Westwood 2023 (promovido, substitui a leitura anterior por metanálise maior e mais recente); Young 2020 → López-Pinar 2026 e Liu 2026 (promovidos); Bikic 2017 → Huang 2025 (OST RCT) e Power 2026 (mediação/subgrupos; não usado como evidência principal); Hupfeld 2019 → Groen 2020 e correção de 2019 (verificada; erro em opção de resposta, sem retratação); Gawrilow & Gollwitzer 2008 → Breitwieser & Reinelt 2026 (promovido). Nenhum catálogo de laboratório/empresa se aplicava; busca por autor/citação fez o papel de catálogo.
6. **Excluídos só por não verificados vs reprovados:** não verificados como eficácia em TDAH (não reprovados): espaçamento, exemplos resolvidos, segmentação, escolha, interesse, multimodal, Pomodoro, body doubling; “dopamine detox” e “8 segundos” não têm artefato primário localizável (reprovados como alegação); estilos de aprendizagem e treino cerebral para far transfer foram reprovados para uso prático; hyperfocus como “superpoder” foi rebaixado; artigo “Pomodoro Technique... Think India Journal 2025” foi descartado por qualidade/indícios de inconsistência (menciona NSCH dos EUA para amostra local na Nigéria); Smart-Pomodoro 2025 foi tratado como usabilidade, não eficácia. Nenhum registro citado foi sinalizado como retratado no Europe PMC; há erratas para Hupfeld 2019 (opção de resposta faltante) e Cortese 2015 (não detalhada aqui).
