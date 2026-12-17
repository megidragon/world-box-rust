# Orbis

Sandbox de simulación divina en pixel-art, escrito en Rust. Moldea continentes,
siembra la vida y observa cómo surgen aldeas, reinos, guerras y rebeliones sin
que nadie las programe una a una: todo emerge de criaturas con necesidades,
oficios y lealtades.

Juego original del género de los simuladores de dios: mundo, especies, pixel-art,
fuente e interfaz son propios.

## Qué hay en el mundo

- **Mundos a medida**, con relieve, costas, colinas y montañas nevadas:
  - *Siete formas*: continentes, pangea, archipiélago, dos mundos separados por
    un océano, un anillo de tierra con un mar interior, una tierra de lagos y
    un lienzo en blanco (solo agua) para dibujar el tuyo.
  - *Cinco tamaños*, de 96x72 a 512x352 casillas.
  - *Ajustes* de cinco grados: cuánta tierra, relieve, clima, humedad,
    bosques, fauna y con cuántos grupos empieza cada pueblo.
  - *Pueblos*: se elige cuáles aparecen.
  - *Semilla*: un número o cualquier palabra. La misma semilla con los mismos
    ajustes da siempre el mismo mundo, y se puede repetir la del actual.
  - *Vista previa*: el mapa que saldrá se dibuja al momento con cada cambio.
- **Ocho biomas**, que reparte el clima y que se pueden pintar:
  - *Templado*, *Árido*, *Frío* y *Frondoso*: praderas, desierto, tundra y selva.
  - *Pantano*: tierra encharcada que frena a quien la cruza, salvo a los
    saurios. Casi no arde.
  - *Sabana*: pasto dorado con pocos árboles. Se cruza deprisa, pero prende
    con una chispa.
  - *Florido*: bosques siempre en flor, con el triple de bayas.
  - *Luminoso*: un bosque raro que brilla de noche, no conoce el invierno y
    sana a quien lo pisa.
- **El terreno pesa**:
  - *Barreras*: el agua y las cumbres nevadas no se pueden pisar, ni los muros
    y fosos que dibujan los dioses. El hielo, en cambio, sí.
  - *Ritmo*: por las montañas se avanza a un tercio del paso, por las colinas
    al 70 % y por la arena al 85 %.
  - *Escaladores*: las cabras y los gólems van por los riscos casi como por
    el llano, los pétreos y los ogros algo mejor que el resto, y los
    dromedarios no se hunden en la arena.
  - *Rutas*: incluso en trayectos cortos se planifica la ruta para rodear una
    montaña si hay paso.
  - *Caravanas*: las carretas se arrastran por colinas, montañas y arena.
- **Ecología viva**: la hierba crece y se espesa, los bosques se extienden y
  envejecen, los arbustos dan bayas. El fuego se propaga según la vegetación y el
  clima (los bosques arden, las praderas húmedas lo frenan). La lava fluye ladera
  abajo y se enfría en roca que vuelve a ser suelo con el tiempo.
- **Hielos**: cuando el invierno aprieta lo bastante para el sitio, el agua se
  hiela desde la orilla, un anillo al día.
  - *Dónde*: los lagos se hielan antes que el mar, y del mar solo las aguas
    someras de las tierras frías, más al sur en una era de Escarcha. El mar
    profundo no se hiela nunca.
  - *Sobre el hielo*: se puede andar, aunque a la mitad de paso. Los rebaños
    cruzan a las islas, los ejércitos pasan los estrechos y los peces quedan
    debajo, sin verse.
  - *Barcos*: no zarpan por el hielo; esperan al deshielo o buscan otra ruta.
  - *Deshielo*: en primavera el hielo adelgaza, se agrieta y cede, y quien siga
    encima tiene que nadar.
- **Biomas que compiten**: cada casilla guarda lo cálida que es, y su humedad
  es la del suelo. Donde el bioma que crece no se aviene con ese clima y el de
  al lado sí, el vecino le gana la casilla, una a una.
  - *Eras*: los desiertos avanzan con la Sequía y retroceden después, los
    pinares bajan con la Escarcha y los pantanos crecen con las Tormentas.
  - *Lo pintado*: un bioma pintado donde no le toca se va perdiendo poco a
    poco, comido por los de alrededor. Los floridos y luminosos aguantan en
    cualquier sitio húmedo que no se hiele.
- **Obras de los dioses**: muros, empalizadas y fosos que se dibujan a mano
  (ver los poderes de *Mapa*).
  - *Muro de piedra*: nadie lo cruza. No arde, para la lava, y un terremoto o
    una explosión pueden tirar tramos.
  - *Empalizada*: tan alta como el muro, pero de estacas: arde.
  - *Foso*: una zanja que nadie cruza. Si toca el mar o un lago, el agua entra
    tramo a tramo y queda un canal por el que pueden pasar los barcos.
  - Las ciudades no construyen sobre ellos ni los atraviesan con caminos, y
    quien esté donde se levanta un muro sale al hueco libre más cercano.
- **Seis pueblos**, cada uno con su forma de vivir:
  - *Humanos*: versátiles; cultivan y construyen con madera.
  - *Silvanos*: longevos y pacíficos; cuidan huertos de bayas y replantan lo que talan.
  - *Pétreos*: robustos; construyen con piedra y cultivan en terrazas sobre las colinas.
  - *Saurios*: belicosos y prolíficos; prefieren las tierras cálidas.
  - *Nívalos*: grandes y velludos, de las tierras frías. No cultivan: llegan
    con sus primeras ovejas o cabras, las ordeñan y crían más mientras tengan
    comida de sobra. El invierno no los frena: ni pasan más hambre ni nacen
    menos. Viven en tiendas redondas de pieles.
  - *Mareños*: anfibios, de las costas. Nadan por las aguas poco profundas
    más deprisa de lo que andan, así que cruzan ríos y bajíos sin puente y se
    ponen a salvo de los enemigos que no nadan. Cultivan algas en el agua,
    levantan parte de sus casas sobre pilotes y tienen puerto desde que son
    campamento.
- **Pueblos que despiertan**: los linajes de lobos, osos, conejos y zorros
  ganan ingenio generación tras generación. Aprenden más deprisa si su linaje
  es astuto, si viven cerca de una ciudad que los ve trabajar y, sobre todo,
  en los bosques luminosos. Cuando un linaje llega al final y tiene al menos
  seis miembros, despierta una partida de hasta dieciséis, allí donde más
  abundan: reciben nombres, una casa y una lengua, y pronto fundan su
  primera ciudad. El resto sigue siendo bestia y empieza a aprender de nuevo.
  - *Aullantes* (de los lobos): cazan en partidas y se defienden en manada.
  - *Hirsutos* (de los osos): lentos y enormes, cuidan huertos de bayas y
    duermen mucho.
  - *Madrigueros* (de los conejos): pequeños, prolíficos y asustadizos.
  - *Raposos* (de los zorros): astutos, prefieren el trato a la pelea.
  - Construyen como el pueblo fundador más parecido. La ficha de cada lobo,
    oso, conejo o zorro muestra cuánto le falta a su linaje para despertar.
- **Fauna** (trece especies, cada una en su paisaje). Las poblaciones se
  regulan solas, con un tope que depende de la tierra firme del mundo (las
  islas no se llenan de bichos) o, para las del mar, del agua.
  - *Herbívoros*: ovejas y conejos en las praderas, ciervos en los bosques,
    cabras monteses que trepan por colinas y montañas sin perder el paso, y
    dromedarios que cruzan la arena y aguantan semanas sin comer. Las cabras
    y los dromedarios ramonean también los arbustos silvestres.
  - *Cazadores*: cada uno caza presas de su tamaño. Los lobos persiguen ovejas,
    ciervos y cabras; los osos, cualquier cosa (y comen bayas); los zorros solo
    se atreven con los conejos y, si no ven ninguno, cazan ratones de campo
    entre la hierba.
    - *Lobos y osos* rehúyen a la gente y no entran en las tierras de los
      pueblos mientras haya caza fuera. El hambre los empuja a por los rebaños,
      y si los hieren sueltan la presa y huyen. La gente los ahuyenta, pero no
      los persigue. Crían más cuantos menos quedan, siempre que haya caza cerca.
  - *Águilas*: anidan en las alturas y vuelan sobre ríos, mares y montañas sin
    caminos. Su sombra se ve en el suelo. Caen sobre los conejos o pescan en
    las aguas someras.
  - *Vida marina*:
    - *Bancos de peces*: plateados, se ven bajo el agua por costas y mares.
      Cuantos menos quedan, más crías salen adelante.
    - *Ballenas*: recorren despacio la alta mar y de vez en cuando salen a
      resoplar, con su canto si están a la vista.
    - *Tiburones*: asoman la aleta, cazan peces y muerden a quien se mete en
      el agua. Persiguen los bancos: un pez solo se esconde entre las rocas,
      así que cuando el pescado escasea son ellos los que pasan hambre.
    - *Cangrejos*: corretean de lado por las playas.
    - *Movimiento*: peces y ballenas nadan en línea recta por agua abierta,
      sin cálculo de rutas, para no robar tiempo al resto del mundo.
  - *Pesca*: las barcas buscan caladeros con bancos de peces, y la captura
    depende de cuántos haya alrededor. Cada redada puede llevarse un banco
    entero, y lo mismo, con menos frecuencia, las cañas desde la orilla: si se
    pesca de más, el caladero se vacía hasta que los peces se recuperan. Las
    águilas también pescan.
  - *Estaciones*: los osos hibernan en invierno sin moverse ni pasar hambre.
  - *Pueblos*: los cazadores aprovechan las piezas nuevas, y nadie teme a
    zorros ni águilas.
- **Monstruos**:
  - *Gólems de roca*: dormitan en las montañas. Cuando despiertan, bajan a
    arrasar la ciudad más cercana y luego vuelven a su guarida.
  - *Sierpes marinas*: recorren los mares profundos y hunden las barcas y naves
    que avistan.
  - *Esqueletos*: se alzan donde murió mucha gente en los últimos años (los
    campos de batalla, las ciudades diezmadas por la peste o el hambre),
    marchan sobre la ciudad más cercana y atacan a los vivos. Pasados unos
    años se deshacen, aunque nadie muera ya de viejo. Son más frecuentes en
    la Era de Discordia y en la Ígnea.
  - *Guardianes del bosque*: gigantes de madera y musgo que duermen en lo
    hondo de los grandes bosques. Si una ciudad tala demasiado en un año,
    puede despertar uno (a los silvanos, que replantan lo que talan, el bosque
    se lo perdona). Persigue a sus leñadores, deja brotes de árbol a su paso
    y, al cabo de unas semanas, vuelve a dormir.
  - *Aves de brasa*: pájaros de fuego que aparecen sobre todo en las eras
    Ígnea y de Sequía. Vuelan prendiendo árboles y pastos de las tierras
    salvajes (de noche brillan) y se consumen en uno o dos años.
  - *Ogros*: brutos solitarios de las colinas. Devoran ovejas, cabras, ciervos
    y dromedarios, y de vez en cuando bajan a saquear la despensa de un pueblo
    pequeño con comida de sobra. Se llevan el excedente, no el último pan.
  - *Tragatierras*: un terremoto puede despertar un gusano colosal que avanza
    bajo tierra, abre simas a su paso y sale a tragarse pueblos.
  - *Avisperos*: nidos del tamaño de una casa en lo hondo de los bosques,
    lejos de las ciudades. Sueltan avispones gigantes, cuya picadura envenena,
    que pican a quien se acerca al nido; sin él, se dispersan.
  - *Tronadores*: espíritus de tormenta que a veces nacen donde cae un rayo.
    Vagan bajo nubes negras y descargan rayos sobre lo que ven.
  - *Ascuas*: lo que queda de quien se consume por la brasa viva (ver
    *Males que transforman*).
  - *Bestias de leyenda*: a veces un monstruo nace señor, con nombre y título
    propios («Gormor el Rompemuros»), dos veces y media la vida y más fuerza.
    Brilla en el mapa, lleva cuenta de sus víctimas y el mundo recuerda quién
    lo abatió.
  - *Defensa*: las torres los atacan y los guerreros les plantan cara. Quien
    abate a uno entra en la crónica.
- **Rasgos y genética**: cada criatura tiene rasgos que cambian su salud, fuerza,
  velocidad, apetito, fertilidad, vista o esperanza de vida.
  - *Hereditarios* (16): robusto, veloz, longevo, fecundo, frugal, gigante,
    ignífugo, albino, melánico... Casi todos tienen un precio, así que cuáles
    prosperan depende de lo que premie el mundo.
  - *Genes*: van en dos copias, una de cada progenitor. Los dominantes se
    manifiestan con una sola copia y los recesivos necesitan las dos, de modo que
    pueden saltarse generaciones en portadores sanos. A veces una cría nace con
    una mutación.
  - *Carácter* (8, solo los pueblos): valiente, cobarde, belicoso, pacífico,
    laborioso, perezoso, ambicioso y carismático. Se aprende sobre todo en casa.
    El de los soberanos pesa en el reino: los belicosos declaran más guerras, los
    ambiciosos fundan más colonias y los carismáticos sofocan rebeliones.
  - *Adquiridos*: veterano, superviviente, bendecido y maldito.
  - *Naturalezas de linaje* (12): a diferencia de los rasgos, son de todo el
    linaje, y cada subespecie tiene las suyas: lanudo, piel dura, venenoso,
    desvelado, dormilón, camadas, manada, astuto, fiero, huidizo, anfibio y
    resistente. Al ramificarse, un linaje hereda las de su padre y a veces gana
    una que encaja con la tierra donde nace (lanudo en el frío, anfibio en el
    pantano, astuto en el bosque luminoso) o pierde otra. Algunas se excluyen:
    nadie es a la vez fiero y huidizo.
- **Casas y culturas**:
  - *Casas*: cada habitante nace en la casa de uno de sus padres. Los reinos
    tienen dinastía: el trono pasa preferentemente a alguien de la casa
    reinante, y la crónica anota cuándo cambia de casa o se extingue una casa
    que dio reyes.
  - *Culturas*: cada ciudad tiene una cultura con dos o tres costumbres
    (guerrera, pacífica, agrícola, marinera, constructora, expansiva,
    prolífica, leal, minera, artesana) que cambian cómo vive, construye,
    guerrea o se arma.
  - *Difusión*: las colonias heredan la cultura de su reino, y las lejanas o
    de ultramar pueden fundar culturas hijas. Las ciudades conquistadas se
    rebelan más mientras conservan su cultura y con los años adoptan la del
    reino. Los reinos de la misma cultura se declaran menos guerras.
- **Religiones**:
  - *Profetas*: en las ciudades sin fe surgen profetas que fundan religiones
    con nombre y dogmas propios: guerra santa, concordia, fecundidad, cosecha,
    proselitismo, obediencia y tolerancia.
  - *Difusión*: las religiones se extienden entre ciudades cercanas, sobre
    todo dentro del mismo reino y desde ciudades con templo. Los templos,
    teñidos con el color de su fe, también resisten conversiones.
  - *Cismas*: las religiones grandes pueden partirse y dar lugar a otras.
  - *Fe de Estado*: la religión de la capital es la del reino. Los reinos de
    la misma fe pelean menos, y los de guerra santa atacan a los infieles.
    Las ciudades de otra fe se rebelan más, salvo si el reino es tolerante.
- **Epidemias**: en las ciudades grandes y abarrotadas brotan enfermedades con
  nombre propio («la tos negra», «el mal del pantano»), cada una con su
  contagio, letalidad y duración. Se transmiten por cercanía: en las calles, a
  bordo de los barcos y con los ejércitos. Los enfermos van más despacio y
  guardan cama, algunos mueren, y quienes sanan quedan inmunes. La crónica
  anota cada brote y su balance.
- **Cansancio y sueño**: trabajar, marchar y pelear cansa; descansar repone un
  poco y dormir, mucho. Cuando no puede más, cada cual se acuesta: la gente
  junto al ayuntamiento de su ciudad, los soldados en campaña donde estén y
  las bestias donde las pille. Quien duerme no ve venir el peligro y despierta
  al primer golpe. Quien no descansa se agota: va más despacio, pega más flojo
  y trabaja peor.
- **Estados**: pasan y se van, cada uno con su efecto mientras dura. Un golpe
  fuerte aturde, el fuego prende (el agua lo apaga), el veneno va restando
  salud, un monstruo cerca asusta, ver caer a un amigo enfurece, una arenga
  inspira, el invierno a la intemperie hiela y una fiesta achispa. Se ven
  sobre cada criatura (zetas, estrellas, llamas, gotas...) y en su ficha.
- **Males que transforman**:
  - *Mal de luna*: las tres noches de luna llena de cada mes, quien lo lleva
    se vuelve lobizón y se lanza contra quien encuentra, empezando por los
    suyos. Su mordisco puede contagiarlo, y el resto del mes es el de siempre.
    Algún séptimo hijo nace con él, y muy de vez en cuando una ciudad
    descubre que alguien de los suyos sale a aullar.
  - *Brasa viva*: la ceniza de los volcanes la deja en quien está cerca. Tras
    unos días de fiebre, el enfermo arde por dentro y de sus cenizas se alza
    un ascua que prende lo que pisa y contagia la brasa con sus golpes. El agua
    la apaga si llega a tiempo.
  - *Cura*: la sanación divina quita los dos males y los estados malos.
- **Linajes**: cuando la mayoría de una población aislada (una ciudad, o los
  animales de una isla) llega a compartir un rasgo que su linaje no tenía, o
  pierde uno que tenía, se separa en un linaje nuevo con nombre propio: «Conejos
  veloces», «Saurios ignífugos de Ssssa». El árbol de cada especie registra de
  dónde viene cada rama y cuándo se extinguió.
- **Ciudades**: crecen de campamento a aldea, pueblo y ciudad. Reparten oficios
  (granjeros, recolectores que también pescan y cazan, leñadores, mineros,
  constructores, guerreros) según lo que les falta, levantan casas, aran campos
  y reclaman territorio.
- **Reinos**: tienen soberano y línea de sucesión. Envían colonos a fundar
  ciudades, declaran guerras a sus vecinos, asedian y conquistan ciudades y
  firman la paz: cuando se les agota la paciencia o, antes, si la guerra les
  cuesta demasiados caídos. Los imperios demasiado grandes sufren rebeliones.
  Cuando hay un incendio en su territorio, los habitantes acuden a apagarlo.
  Ante una fiera, solo los soldados salen a su encuentro si está cazando; el
  resto se aparta.
- **Diplomacia e intrigas**:
  - *Opinión*: cada reino juzga a los demás por especie, cultura, fe,
    enemigos comunes, guerras recientes, el carácter de sus soberanos y las
    fricciones de frontera.
  - *Alianzas*: los reinos afines se alían, y si atacan a uno, sus aliados
    entran en la guerra.
  - *Vasallaje*: una guerra ganada con conquistas frente a un rival débil
    acaba en vasallaje. El vasallo paga tributo en comida y madera, no hace la
    guerra por su cuenta, sigue a su señor a las suyas y, cuando se hace
    fuerte, se alza para recobrar la independencia.
  - *Complots*: tramas que maduran en secreto. Alguien con un rencor o una
    ambición empieza una, se suman los de su cuerda y mes a mes se acerca a su
    fin o a ser descubierta. Cuantos más son, antes llega, y más fácil es que
    alguien se vaya de la lengua: entonces ajustician al cabecilla y a parte
    de los suyos. Hay siete:
    - *Usurpación*: nobles de otra casa contra un soberano débil.
    - *Secesión*: una ciudad descontenta se separa del reino.
    - *Partido de la guerra* y *partido de la paz*: arrastran al reino a una
      guerra contra su peor enemigo o lo sacan de la que libra.
    - *Magnicidio*: quien juró vengarse del soberano intenta matarlo.
    - *Cisma*: un predicador parte la fe de su ciudad.
    - *Rito prohibido*: malditos y amargados llaman a un monstruo, o sale mal
      y el cabecilla acaba maldito por la luna.
- **Vida emocional**: cada persona de los pueblos tiene su mundo interior.
  - *Ánimo*: de «por los suelos» a «radiante». Depende del carácter, del
    hambre, la salud, la ciudad y la guerra, y de los recuerdos: una boda, una
    fiesta, una riña o una muerte pesan unos años y luego se desvanecen.
  - *Parejas y familia*: los adultos que congenian se casan, tienen juntos a
    sus hijos, un 20 % más que el resto, y lloran a los suyos cuando mueren.
    Nadie se casa con sus progenitores ni con sus hermanos.
  - *Amistades y rencores*: los vecinos se tratan mes a mes. Según el
    carácter de cada uno nace una amistad o una enemistad, que puede acabar a
    golpes y, entre los más impulsivos, en un duelo a muerte. Las heridas de
    la gente sanan con el tiempo, si come y no está enferma.
  - *Venganza*: cuando alguien cae a manos de otro, su familia puede jurar
    vengarlo. Los vengativos y los valientes salen a buscar al culpable.
  - *En qué se nota*: quien es feliz trabaja más deprisa y quien no lo es,
    más despacio. Los más desdichados se mudan con su familia a una ciudad más
    alegre, las ciudades infelices se rebelan más, y la familia y los amigos
    acuden si atacan a uno de los suyos.
  - *Fiestas*: una buena cosecha, una conquista, una boda del soberano o una
    maravilla se celebran diez días en torno al ayuntamiento.
  - *Bodas reales*: un soberano puede casarse con alguien de la casa reinante
    de un reino amigo, y los dos reinos se acercan. Si ha jurado vengarse de
    alguien de otro reino, se alejan.
  - *Rasgos*: alegre, melancólico, vengativo e indulgente.
  - *En el juego*: la ficha de cada persona muestra su ánimo, su pareja, sus
    amistades, sus rencores y lo que más le pesa; la de la ciudad, el ánimo de
    sus vecinos. Al acercar la vista, corazones, notas, lágrimas y chispas
    flotan sobre quien siente algo fuerte.
- **Magia**: unas pocas personas descubren de jóvenes que tienen el don. Se
  da más en unos pueblos que en otros, y en algunas casas corre por la sangre.
  - *Seis artes*, cada una con un hechizo para los días tranquilos y otro para
    el peligro:
    - *Savia*: madura los campos; ata con raíces a quien ataca.
    - *Lluvia*: riega en verano y apaga incendios; descarga centellas.
    - *Brasa*: da calor en invierno y aviva la fragua; lanza lenguas de fuego.
    - *Bálsamo*: cura a enfermos y alivia penas; cierra heridas en combate.
    - *Roca*: adelanta las obras y saca piedra; empuja a quien se acerca.
    - *Voz*: hace crecer los rebaños; ahuyenta a fieras y enemigos.
  - *Fuerza y práctica*: cada hechizo gasta fuerza, que vuelve con los días.
    Con la práctica se pasa de aprendiz a hábil y a eminente.
  - *Desbordes*: a veces un hechizo se va de las manos, sobre todo a quien
    aprende: incendios, rayos, temblores, maleza en los campos o lobos.
  - *Lo que piensa cada reino*: depende de sus costumbres, su fe, su soberano y
    lo que la magia ha hecho por él. Unos buscan a quien tiene el don, le dan
    un sitio en la corte y abren una escuela. Otros lo persiguen: hay quien lo
    esconde, quien huye a un reino que lo acoja y quien acaba en el destierro.
  - *Entre reinos*: dos que la aprecian se llevan mejor; uno que la busca y
    otro que la teme, peor.
- **Saberes y edades**:
  - *Saber*: cada reino acumula saber año tras año: más cuanto más grandes
    sus ciudades, con templos, mercados y talleres, y con socios comerciales,
    porque las ideas viajan con las caravanas.
  - *Descubrimientos*: veinticuatro, en cinco niveles, cada uno con un efecto
    real:
    - *Alfarería*: cabe un 15 % más de comida.
    - *Arado*: los campos se trabajan un 20 % más deprisa.
    - *Cantería*: se construye un 20 % más deprisa y se empiedran los caminos.
    - *Rueda*: las caravanas van un 25 % más rápido y cargan la mitad más.
    - *Ganadería*: los rebaños que pastan junto a la ciudad dan alimento.
    - *Escritura*: el saber se acumula un 25 % más deprisa.
    - *Navegación*: los barcos van un 20 % más rápido y las barcas pescan más.
    - *Herrería*: sin ella no se forja el hierro, aunque haya taller.
    - *Medicina*: las enfermedades matan la mitad y se curan antes.
    - *Riego*: mejores cosechas, sobre todo en tierra árida y de sabana.
    - *Silvicultura*: replantan lo que talan, y el bosque no se enfada.
    - *Arquería*: las torres disparan más lejos y la mitad más deprisa.
    - *Moneda*: los mercados recaudan más y el comercio rinde más.
    - *Astronomía*: un calendario para sembrar, con mejores cosechas e
      inviernos que dañan menos los campos.
    - *Arquitectura*: cada casa aloja a una persona más y los puentes llegan el
      doble de lejos.
    - *Saneamiento*: brotan muchas menos enfermedades y se contagian peor.
    - *Táctica*: los guerreros golpean un 20 % más fuerte.
    - *Diplomacia*: los demás reinos los miran mejor.
    - *Leyes*: las provincias se rebelan mucho menos.
    - *Cartografía*: las rutas comerciales llegan un 30 % más lejos.
    - *Fortificación*: las ciudades resisten los asedios casi el doble.
    - *Pararrayos*: las tormentas no queman sus tierras ni dañan sus casas.
    - *Pólvora*: los ejércitos rinden las ciudades el doble de rápido.
    - *Imprenta*: el saber crece un 30 % más deprisa y lo que otros ya saben
      cuesta la mitad.
  - *Elección*: cada pueblo se inclina por lo suyo (los pétreos por la
    piedra y el hierro, los silvanos por la medicina y los astros...).
  - *Difusión*: lo que otro reino ya sabe se aprende un 25 % más barato.
    Los rebeldes conservan el saber de su antiguo reino, y quien conquista
    una ciudad puede aprender de ella.
  - *Edades*: según cuánto sabe, el reino vive en la Edad de los
    Fundadores, de los Artesanos, de los Sabios o de Oro. La crónica anuncia
    cada edad nueva y al primer reino que domina cada saber.
  - *Árbol de saberes* (`B`, o el botón de la ficha de una ciudad): lo que
    domina cada reino, lo que estudia y lo que tiene a su alcance. Con un clic
    los dioses le inspiran uno que ya pueda aprender.
  - *En el juego*: el inspector de ciudad muestra la edad del reino, sus
    saberes y lo que estudia. La lista de reinos marca la edad con puntos, y
    al pasar el ratón por un reino se ve qué sabe.
- **Idiomas**: cada pueblo empieza con su lengua, con 32 palabras propias.
  - *Nombres*: muchas ciudades se llaman por lo que hay allí, en la lengua de
    quien las funda («costa de la luna», «monte del águila»).
  - *Deriva*: las ciudades que pasan quince años sin trato con el resto de
    sus hablantes (ni reino común, ni alianza, ni comercio) acaban hablando
    una lengua hija. Cambian algunos sonidos y unas cuantas
    palabras, y los nombres de quienes nacen allí suenan distinto.
  - *Contagio*: la lengua de la capital gana terreno en su reino, más aún
    donde hay libros escritos en ella, y la de las ciudades grandes, en sus
    rutas comerciales. Las lenguas que tratan entre sí se prestan palabras.
  - *En qué se nota*: los reinos que comparten lengua se aprecian más y
    comercian con más provecho. Las provincias que hablan otra se rebelan
    más. Una lengua y su hija se entienden; dos hermanas ya no.
  - *Muerte*: una lengua que nadie habla sigue viva solo en sus libros.
- **Libros**: donde se conoce la escritura, la gente escribe.
  - *Géneros*, cada uno con su efecto donde saben leerlo:
    - *Tratados*: el reino aprende más deprisa, sobre todo lo que explican.
    - *Crónicas*: la ciudad se siente parte de su reino y se rebela menos.
    - *Libros sagrados*: su fe se extiende mejor y resiste a las demás.
    - *Viajes*: mejoran lo que se piensa del reino que describen.
    - *Poemas y cuentos*: alegran a quien los lee.
  - *Autoría*: escribe quien tiene algo que contar, según su carácter y lo
    que ve: las guerras de su reino, su fe, los saberes que domina. Uno de
    cada catorce libros sale obra maestra, y todos quieren copiarlo.
  - *Copias*: viajan por las rutas comerciales y entre las ciudades de un
    reino, y con la imprenta, el doble de deprisa.
  - *Bibliotecas*: en el ayuntamiento caben tres libros. Las ciudades que lo
    llenan levantan una biblioteca para doce más, con sabios que traducen lo
    que nadie entiende y, con mucha paciencia, descifran las lenguas muertas.
  - *Pérdidas*: si cae la biblioteca, arden sus libros; si cae la ciudad,
    quedan enterrados en sus ruinas hasta que alguien los desentierre o se
    pudran. Los conquistadores se llevan los mejores a su capital, y los de
    una fe de guerra santa queman los ajenos. Sin copias, un libro se da por
    perdido.
  - *En el juego* (`I`, o el botón de la ficha de una ciudad): todos los
    libros del mundo o los de una ciudad, con autor, resumen y paradero, y el
    árbol de las lenguas con su vocabulario.
- **Maravillas**: seis grandes obras, una de cada en todo el mundo.
  - *Requisitos*: cada una necesita un descubrimiento, una ciudad de cierto
    tamaño, madera, piedra y oro. Los canteros tardan años en levantarla
    (mientras tanto se ve en transparencia con su avance), y cada reino solo
    construye una a la vez.
  - *Efectos*:
    - *Gran Biblioteca* (escritura): su reino acumula saber un 50 % más
      deprisa, y en su ciudad caben cuarenta libros más.
    - *Faro* (navegación, con puerto): barcos más rápidos, más pesca y rutas
      por mar más largas. De noche, su luz gira sobre el mar.
    - *Acueducto* (arquitectura): cada ciudad del reino aloja a seis personas
      más.
    - *Gran Bazar* (moneda): mercados que recaudan un 50 % más y una ruta
      comercial más por ciudad.
    - *Observatorio* (astronomía): dos más por cosecha y campos que no temen
      al invierno.
    - *Santuario* (cantería, en una ciudad con fe, con el color de esa fe):
      nacen más niños y hay menos revueltas.
  - *Conquista*: una maravilla sirve a quien tenga su ciudad, así que cambia
    de manos con las conquistas, y puede derrumbarse en un asedio. Entonces
    queda libre para que otro la levante.
  - *Crónica*: anuncia cada obra que empieza, cada maravilla que se alza o
    cambia de manos y cada derrumbe.
- **Graneros y talleres**:
  - *Graneros*: las aldeas con campos que llenan la despensa levantan un
    granero de madera (las ciudades grandes, dos). Cada uno guarda mucha más
    comida sin que se eche a perder, así que una buena cosecha de otoño da
    para pasar el invierno. El inspector muestra la comida que cabe.
  - *Talleres*: los pueblos que crecen montan un taller, con chimenea
    humeante. Sus herramientas hacen que leñadores, mineros, campesinos y
    constructores trabajen un 25 % más deprisa.
  - *Forja*: el hierro solo se trabaja en la forja de un taller. Sin él no
    hay espadas de hierro ni cotas de malla, por mucho mineral que haya.
    Cada arma forjada suena a yunque y suelta chispas, y de noche la fragua
    brilla.
- **Caminos**: las ciudades abren caminos hacia las de su reino, sus aliadas y
  sus socias comerciales.
  - *Obras*: los constructores los abren casilla a casilla, y a menudo los de
    las dos ciudades se encuentran a mitad de camino. Cuestan madera.
  - *Calzadas*: cuando el reino domina la cantería, los empiedran.
  - *Ritmo*: por una senda se anda un 35 % más deprisa, y por una calzada, un
    60 %. Anulan el freno de pantanos, colinas y montañas. Sirven a todos: a
    las caravanas y también a los ejércitos enemigos.
  - *Cortafuegos*: el fuego no prende en ellos.
  - *Olvido*: los que nadie pisa durante años se los come la hierba.
- **Puentes**: donde un río o un estrecho corta el camino, se tiende un puente
  recto de orilla a orilla.
  - *Obras*: al principio son de madera, sobre aguas someras y de hasta seis
    casillas. Con arquitectura llegan a catorce, incluso en aguas profundas, y
    con cantería se rehacen en piedra. Cuestan el triple que un camino.
  - *Paso*: unen las tierras para todos: gente, caravanas, colonos, ejércitos
    enemigos y fieras. Los barcos y los peces pasan por debajo.
  - *Ruina*: los de madera arden y los tornados los rompen. Terremotos y
    explosiones derriban unos y otros, y los que nadie cruza acaban cayendo.
    Si las ciudades siguen en buenos términos, los reparan.
- **Comercio y mercados**:
  - *Mercados*: las aldeas que crecen levantan un mercado, cuyo toldo lleva el
    color del reino. Cada mes recauda oro de la gente.
  - *Uso del oro*: compra fuera, y caro, lo que falta: comida en tiempos de
    hambre y madera y piedra para las obras. Con las arcas llenas paga a los
    canteros.
  - *Rutas comerciales*: cada año, las ciudades con mercado buscan socios en
    paz cerca: por tierra si están en la misma tierra, por mar si sus puertos
    dan al mismo mar. Por ellas van y vienen caravanas tiradas por bueyes y
    barcos mercantes con la vela a rayas.
  - *Cargamentos*: cada convoy lleva lo que su ciudad puede ceder (comida,
    madera, piedra o mineral) a la que lo necesita, y cobra en oro. Si no hay
    nada que llevar, el trato también deja algo de oro.
  - *Diplomacia*: los socios comerciales se aprecian más y se declaran menos
    la guerra. Una guerra o la pérdida del mercado o del puerto cierra la ruta.
  - *Saqueos*: los soldados enemigos en guerra saquean las caravanas y se
    llevan la carga a su ciudad, los gólems las destrozan, las sierpes hunden
    los barcos mercantes, y los rayos y meteoritos acaban con unas y otros.
    Tras un saqueo, la ruta vuelve a enviar un convoy pasado medio año.
  - *Inspección*: las caravanas y los barcos se pueden seleccionar y seguir.
    `C` dibuja todas las rutas (doradas por tierra, azules por mar), y las de
    la ciudad elegida se ven siempre.
- **Defensas y armas**:
  - *Torres de vigía*: las aldeas levantan torres (más cuanto más crecen) que
    disparan flechas a los soldados enemigos y a las fieras que atacan.
  - *Murallas*: los pueblos se rodean de una empalizada y las ciudades, de una
    muralla de piedra. Frenan los asedios y protegen a quienes defienden junto
    al ayuntamiento.
  - *Armas forjadas*: los herreros de cada ciudad arman a sus guerreros y a su
    soberano con lo que hay en sus almacenes, unas pocas piezas en cada
    revisión, y cambian lo que llevan cuando pueden hacer algo mejor.
    - *Materiales*: madera y piedra en cualquier parte, hierro y acero en la
      forja de un taller, y hierro estelar cuando cae un meteorito cerca.
    - *Piezas*: lanzas, hachas, espadas y mazas; escudos, cotas y corazas.
    - *Calidad*: tosca, corriente, buena, excelente o magistral. Los talleres,
      las ciudades grandes y la costumbre de los artesanos ayudan.
    - *Desgaste*: cada golpe gasta el arma y cada golpe recibido, la defensa,
      hasta que se rompen.
    - *Obras maestras*: llevan nombre propio («la Segur del Alba») y quien las
      forjó queda en la crónica. Una que se cobra seis vidas se vuelve arma de
      leyenda, una reliquia más.
  - *Mineral de hierro*: los mineros lo sacan sobre todo de las montañas.
- **Ejércitos y batallas**: un reino en guerra no manda a sus soldados de uno
  en uno, los reúne.
  - *Campamento*: la tropa se junta en la capital, entre tiendas, y parte
    cuando son bastantes para la ciudad que van a atacar. Uno de cada cuatro
    guerreros se queda de guardia.
  - *General*: manda quien más batallas ha ganado o tiene madera para ello, y a
    veces el propio soberano. Nadie se le adelanta en la marcha, y espera a
    quienes se quedan atrás. Cerca de su general la tropa golpea más fuerte, y
    más aún si tiene fama. Si cae, los suyos flaquean.
  - *Estandarte*: alguien lo lleva en alto con el color del reino. Si el
    enemigo lo arrebata, es una afrenta que dura décadas, y el reino tarda dos
    años en alzar otro. Se recupera al vencer a quien lo guarda o tomarle una
    ciudad.
  - *Asedios*: ante murallas o torres se monta un ariete, una catapulta (con la
    rueda y la cantería) o un cañón (con la pólvora). Abren brecha en la
    muralla, derriban torres y, si se quedan sin nadie que las guarde, arden.
  - *Prudencia*: un ejército muy inferior se retira a casa a reponerse, y
    vuelve si una ciudad propia tiene al enemigo a las puertas.
  - *Batallas*: cuando chocan ocho soldados o más, la batalla recibe el nombre
    del lugar («Segunda batalla de las colinas de Valdor») y pasa a la crónica
    con su vencedor, sus generales y sus caídos. Deja recuerdos en quienes la
    vivieron, y quien pierde varias pide antes la paz.
- **Ruinas y expediciones**: una ciudad que cae, tomada, quemada o vacía, deja
  ruinas en el mapa.
  - *Escombros*: columnas rotas donde estaban el ayuntamiento, el templo o la
    biblioteca, y muros bajos donde estaban las casas. Con los años se
    desmoronan, y cuando no queda ninguno las ruinas desaparecen.
  - *Lo enterrado*: el oro de su tesoro (más cuanto mayor fue la ciudad) y los
    libros que nadie salvó, que cuentan como perdidos y se pudren poco a poco.
  - *Expediciones*: las ciudades con gente de sobra mandan de tres a cinco
    personas, las más valientes y ambiciosas, a excavar las ruinas que tienen
    a pie a menos de 64 casillas. Van, excavan unas semanas y vuelven con el
    oro para las arcas y los libros para sus estantes. Un libro que se daba
    por perdido vuelve a leerse. Las bibliotecas, las arcas vacías y los
    soberanos ambiciosos animan a ir; la guerra lo frena. Nadie excava en
    tierras de otra ciudad.
  - *Peligro*: donde murió mucha gente, los muertos pueden alzarse contra
    quienes excavan, y hay expediciones que no vuelven. Lo que llevaban se
    queda en las ruinas.
  - *Ciudades nuevas*: la ciudad que crece sobre unas ruinas las desescombra
    al construir encima (o poco a poco) y se queda con lo que guardaban.
  - *En el juego*: un clic en los escombros muestra qué ciudad fue, cuándo
    cayó, qué guarda y quién la está excavando.
- **Reliquias**: objetos únicos, con nombre propio, que sobreviven a quien los
  tiene y guardan su historia: quién los llevó, quién los heredó, a quién se
  los arrebataron, bajo qué ruinas estuvieron y quién los desenterró.
  - *Armas legendarias*: los reinos que saben forjar el hierro y tienen taller
    forjan de vez en cuando una para su mejor guerrero («la Espada del
    Alba»). Quien la lleva golpea un 30 % más fuerte.
  - *Coronas*: un reino de tres ciudades o más con oro en su capital labra la
    suya. Guardada en la capital, corona a cada soberano y aplaca revueltas y
    complots. Si otro reino la toma al conquistar la capital, se la queda
    para coronar a los suyos, o la guarda como botín. Al reino que la pierde
    le cuesta más revueltas y rencor hacia quien la tiene.
  - *Reliquias sagradas*: al morir un profeta, los fieles guardan algo suyo
    (su báculo, su manto, sus huesos). Su fe se predica mejor desde esa
    ciudad y resiste allí a las demás. Un reino de guerra santa destruye las
    de otras fes al conquistar.
  - *Trofeos*: quien abate un gólem, una sierpe, un guardián, un ave de brasa
    o un ogro se queda algo de la bestia, y su ciudad está más contenta.
  - *De mano en mano*: un arma o un trofeo pasa a quien mata a su dueño; si
    muere de otro modo, a su pareja, a su descendencia o a su casa, o a la
    ciudad, que se lo da a su mejor guerrero. Lo que queda en el suelo lo
    recoge el siguiente que pasa, o se olvida. Lo que guarda una ciudad se lo
    llevan sus conquistadores, y si cae queda bajo sus ruinas, donde las
    expediciones pueden encontrarlo.
  - *En el juego*: el inspector dice qué lleva cada persona y qué guarda cada
    ciudad o ruina, quien lleva un arma legendaria la luce en el mapa, y la
    pestaña *Reliquias* de las guerras cuenta la historia de cada una.
- **Vetas**: hierro, oro, sal y gemas que asoman donde el terreno las favorece
  (la sal, en playas y desiertos; las gemas, en las cumbres y en los bosques
  luminosos).
  - *Explotación*: los mineros van primero a las vetas a su alcance, salvo que
    falte piedra. El oro llena las arcas, la sal conserva la comida y la que
    sobra se vende, y las gemas valen mucho: la mejor acaba de regalo para la
    pareja de quien la encuentra.
  - *Se agotan y vuelven*: cada veta tiene unas cuantas cargas (se ven al pasar
    el ratón), y con los años afloran otras. Las laderas que se desmoronan dejan
    vetas a la vista, algunos meteoritos dejan hierro y la lava, al enfriarse,
    hierro o gemas.
- **Erosión**: el relieve cambia poco a poco, siglo a siglo.
  - *Costas*: el mar gasta los cabos y rellena las calas, y las corrientes, que
    cambian con las décadas, comen unos tramos y dejan playas en otros. Solo
    devuelve lo que se llevó, y nunca parte una tierra en dos ni une dos.
  - *Laderas*: las más empinadas se desmoronan hasta asentarse. Los árboles las
    sujetan, así que talar un monte lo gasta. La lluvia las arrastra más.
  - *Lo construido* aguanta: ni las casas ni los puentes se quedan en el aire.
- **Puertos y barcos**: las ciudades costeras levantan un puerto en la orilla
  de un mar abierto (los lagos no cuentan).
  - *Barcas de pesca*: salen a faenar mar adentro, mejor en aguas profundas,
    y vuelven con comida.
  - *Colonias en otras islas*: cuando una ciudad no tiene sitio en su isla,
    fleta una nave para llevar colonos a otra.
  - *Invasiones*: los reinos en guerra con enemigos que no pueden alcanzar a
    pie embarcan a sus guerreros, desembarcan cerca de la ciudad enemiga y la
    asedian. Si la conquistan, se quedan como guarnición.
  - *Naufragios*: los rayos y los meteoritos hunden los barcos, con su pasaje,
    y los que quedan varados en tierra se pierden.
- **Eras**: cada 25 a 45 años el mundo entra en una nueva era que cambia el
  crecimiento, el fuego, la natalidad, el hambre, la guerra y los desastres:
  Calma, Bonanza, Sequía, Tormentas, Escarcha, Ígnea y Discordia.
- **El tiempo**: a velocidad x1 un día pasa en un segundo y un año, de 365
  días, en seis minutos; la barra superior lleva el año, la estación y el día.
  - *Dos relojes*: en cada día las criaturas dan veinte pasos: andan,
    trabajan, cazan y luchan a su ritmo, de modo que en un día hacen muchas
    cosas. Las ciudades, los reinos, los nacimientos, la edad, el hambre, las
    plantas, la fe, el saber, las estaciones y las eras siguen el calendario.
  - *Trabajo con medida*: leñadores, mineros, recolectores y barcas de pesca
    descansan cuando los almacenes de su ciudad están llenos, y las caravanas
    se quedan semanas en cada mercado.
  - *Velocidades*: de x1 a x64 (un año en unos seis segundos). Las más altas
    dan más pasos por fotograma, sin quedar atadas a los fotogramas.
- **Estaciones**: cada año pasa por primavera, verano, otoño e invierno.
  - *Efectos*: la primavera trae más nacimientos y crías y hace crecer más
    deprisa la hierba y los bosques. El verano seca el campo y el fuego se
    propaga más. El otoño da las mejores cosechas. En invierno los campos de
    las tierras frías y templadas apenas avanzan, nacen menos niños, casi no hay
    crías y aprieta el hambre.
  - *Aspecto*: la nieve cae a ratos y se asienta por biomas, antes y más
    espesa en las tierras frías y en las alturas. Los desiertos apenas la ven.
    Los lagos y los mares fríos se hielan de verdad (ver *Hielos*), los bosques se tiñen de oro y rojo
    en otoño y se cargan de nieve en invierno, y la primavera se llena de
    flores.
  - *Era de Escarcha*: alarga y endurece el invierno.
  - *Velocidad*: a x8 y x16 el aspecto se suaviza y a x32 y x64 se funde en
    un verano templado, pero los efectos siguen.
- **Día y noche**: un ciclo de luz solo visual (en la simulación un día dura
  un segundo, demasiado poco para verlo), de unos dos minutos y medio a
  velocidad x1.
  - *Luz*: el mundo se dora al amanecer y al atardecer y se vuelve azul de
    noche.
  - *Luces nocturnas*: se encienden las ventanas, los fuegos de las casas
    comunales, las antorchas de las torres, los templos, los faroles de los
    barcos, los incendios y la lava. Los relámpagos iluminan la noche.
  - *Sonido*: de noche cantan los grillos y alguna lechuza en lugar de los
    pájaros, salvo en invierno.
- **Desastres espontáneos**: tormentas eléctricas con lluvia, lluvias de
  meteoritos, terremotos, incendios forestales, erupciones volcánicas, plagas
  de langosta que devoran cosechas y pastos, gólems que despiertan, sierpes
  marinas que aparecen, muertos que se alzan, aves de brasa, ogros y tornados.
  Son más o menos frecuentes según la era (con 10 años de gracia al principio).
- **Leyes del mundo**: 53 interruptores para permitir o prohibir
  asentamientos, colonias, caminos, puentes, navegación, comercio, saberes, idiomas, libros, magia, religiones, alianzas, complots, guerras, ejércitos, ruinas y expediciones, reliquias, rebeliones, natalidad, envejecimiento, vida emocional, riñas y venganzas,
  cansancio y sueño, estados, naturalezas de linaje, despertares, armas forjadas, males que transforman, bestias de leyenda,
  hambre, enfermedades, cría animal, depredadores, crecimiento vegetal, avance de los
  bosques, propagación del fuego, la erosión, las vetas nuevas, los hielos, los biomas que compiten, las estaciones, el día y la noche, cada tipo
  de desastre, el ciclo de eras, las mutaciones y la aparición de linajes. Restringen al mundo, nunca al
  jugador.
- **Partidas**: 6 ranuras de guardado con resumen (año, población, reinos,
  era), guardado y carga rápidos, y escritura atómica para no corromper una
  partida si algo falla a medias.
- **Autoguardado**: cada 5 minutos (o 10, 20 o nunca), al cerrar el juego y al
  cambiar de mundo.
  - Cada mundo tiene su propia copia y se conservan las de los tres últimos,
    en la ventana de partidas.
  - Se escribe en segundo plano, sin parar el juego.
  - Un mundo recién abierto que nadie ha tocado no ocupa sitio.
  - Empezar otra vez el mismo mundo no borra la copia del que ya tenía años.
  - `--continue` retoma el último mundo al arrancar.
- **Poderes divinos**:
  - *Terreno*: elevar, hundir, pintar océano, aguas, arena, tierra, colinas,
    montaña o cumbre, dibujar caminos, tender puentes, verter lava y
    erosionar (siglos de viento y lluvia de una vez).
  - *Mapa*: muro de piedra, empalizada y foso, que se pintan con el pincel.
    - *Copiar terreno*: un clic copia el trozo de tierra bajo el pincel, con
      sus alturas, biomas, plantas, muros y fosos, y los siguientes lo ponen
      donde quieras. Mayúsculas y clic copia otro. Las casas que haya debajo
      se respetan.
    - *Borradores*: cada uno quita una sola cosa y deja el resto. La hoz quita
      la hierba, las bayas y las cosechas; el hacha, los árboles y las
      empalizadas; el pico, las vetas y los muros; la esponja, el fuego, la
      ceniza, la lava, el hielo y los fosos secos; la pala devuelve la tierra
      al bioma que le toca por clima; y el derribo quita solo lo construido.
    - *Mover fronteras*: se empieza a pintar dentro de una ciudad y su
      frontera se extiende por donde pasa el pincel, aunque sea tierra de
      otra. Las casas ajenas siguen siendo de su dueño.
    - *Quitar tierras*: deja sin dueño la tierra bajo el pincel, salvo la de
      los edificios.
  - *Biomas*: un pincel para cada uno de los ocho. Lo que crece en la tierra
    cambia con ella.
  - *Naturaleza*: bosque, fertilizar, lluvia, arrasar y vetas de hierro, oro,
    sal y gemas.
    - *Helar*: un hielo grueso sobre el agua, por el que se puede andar, y
      deja ateridos a quienes estén allí. Con el calor acaba derritiéndose.
    - *Deshelar*: derrite el hielo; quien esté encima tendrá que nadar.
  - *Pueblos* y *Criaturas*: generar cualquiera de las 34 especies, monstruos
    y pueblos despiertos incluidos (los monstruos que envían los dioses
    llegan despiertos).
  - *Vida*: bendición, maldición, mutación (reescribe un gen, que heredarán
    las crías), peste (desata una enfermedad nueva) y sanación.
    - *Alegría*: levanta el ánimo de la gente tocada y borra sus penas.
    - *Amor*: quienes estén libres se enamoran de dos en dos; los demás traban
      amistad.
    - *Rencor*: enemista a la gente tocada.
    - *Musa*: la persona más cercana de una ciudad escribe una obra maestra.
    - *Don de la magia*: se lo da a la persona más cercana; si ya lo tiene,
      cambia de arte.
    - *Apagar la magia*: quita el don a toda la gente tocada.
    - *Clonar*: un doble de cada criatura tocada, con sus genes, rasgos, edad
      y hogar.
    - *Mano*: levanta criaturas y las suelta donde quieras.
    - *Rasgos*: un editor para dar o quitar cualquier rasgo a una criatura,
      también desde su ficha. Los hereditarios pasan a sus crías.
    - *Poseer*: la criatura que toques pasa a tu mano. `WASD` la mueve, un
      clic la manda ir a un sitio o atacar a alguien, `X` ataca al enemigo más
      cercano y `Esc` la suelta. Mientras la llevas es más rápida y fuerte, no
      hace nada por su cuenta y la cámara la sigue; un recuadro cuenta sus
      bajas.
    - *Despertar*: el linaje de los lobos, osos, conejos o zorros que toques
      gana ingenio de golpe; si son bastantes, despiertan como pueblo.
    - *Editar pueblos*: sobre una ciudad, abre un editor para dar o quitar
      costumbres a su cultura y dogmas a su fe, hacerle adoptar otra cultura,
      fe o lengua (o fundar una nueva), poner otra casa en el trono y cambiar
      cualquier nombre. Sobre una criatura, cambia las naturalezas de su linaje.
  - *Catástrofes*: fuego, rayo, meteorito, terremoto, tormenta, langostas y
    lluvia de meteoritos.
    - *Tornado*: vaga a su antojo, lanza criaturas por los aires, arranca
      árboles, rompe casas y hunde barcos. Muere al chocar con una cumbre.
    - *Volcán*: escupe lava donde se abre. En el mar, levanta una isla.
    - *Pólvora*: barriles que esperan una chispa. El fuego, un rayo u otra
      explosión los hace estallar en cadena.
    - *Cataclismo*: arrasa una región, abre un mar en su lugar y su onda
      expansiva llega mucho más lejos.
    - *Mal de luna* y *Brasa viva*: dejan uno de los males que transforman en
      quien toques.
    - *Bestia de leyenda*: da nombre, vida y fuerza de señor al monstruo que
      toques.
  - *Reinos*: sembrar discordia, imponer la paz, sellar una alianza,
    instigar un complot (eliges cuál de los siete trama la ciudad) o confundir
    la lengua de una ciudad (*Babel*).
    - *Nombrar general*: da el mando de un ejército a quien tú quieras.
    - *Arenga*: cura a los soldados y enardece a sus ejércitos durante un mes.
    - *Llamada de las ruinas*: la ciudad más cercana que pueda llegar a pie
      manda una expedición a las ruinas que elijas.
    - *Arma de leyenda*: entrega un arma legendaria a quien esté más cerca.
- **Interfaz**:
  - *Crónica*: acontecimientos clicables para ir al lugar.
  - *Inspector*: de criaturas (con linaje y sus naturalezas, casa,
    generación, rasgos, genes recesivos que portan, cansancio, estados, males,
    complots en los que andan y sus armas forjadas), de ciudades (con su cultura, religión,
    dinastía, defensas, puerto y reliquias), de barcos (con su rumbo y su
    pasaje) y de ruinas (con lo que guardan y quién las excava).
  - *Árbol de linajes* de cada especie, con las naturalezas de cada uno.
  - *Capas del mapa*: el botón *Mapa* (o `Mayús+K`) tiñe las ciudades y sus
    tierras por reino, cultura, fe, lengua, casa reinante o pueblo, con una
    leyenda de los grupos más extendidos.
  - *Crónicas* (`U`): los complots en curso y los pasados, con botones para
    instigar cada uno; las bestias de leyenda vivas y caídas; las mejores
    piezas de las forjas; y los males, los despertares y las naturalezas
    ganadas y perdidas.
  - *Historia en gráficas*: población de cada pueblo y de la fauna, de los
    reinos más poblados y del mundo (ciudades, reinos, guerras, barcos y
    religiones), año a año.
  - *Minimapa*: muestra lo que ve la cámara; un clic o un arrastre lleva la
    vista a cualquier parte del mundo.
  - *Guerras*: las que hay en curso, con sus ejércitos, ciudades tomadas y
    caídos; las últimas 80 batallas; los generales y estandartes perdidos; y
    las reliquias, con su paradero y su historia.
    Un clic lleva al lugar. En el mapa, dos espadas cruzadas marcan cada
    batalla con los que quedan en cada bando.
  - *Logros*: 67 hitos (la primera ciudad, un siglo de historia, un linaje
    nuevo, un profeta, un desembarco, un monstruo abatido, un complot que
    triunfa, un mundo diverso, diez rutas comerciales, unas arcas llenas, todas
    las especies de animales a la vez, los muertos alzados, una despensa a
    rebosar, diez talleres, una pesca milagrosa, la Edad de Oro, las seis
    maravillas, un guardián del bosque despierto, un ogro abatido, un libro
    rescatado de unas ruinas, una corona usurpada, un pueblo que despierta,
    una noche de lobizón, una bestia de leyenda abatida...). Se anuncian al conseguirse y se guardan
    entre partidas en `~/.local/share/orbis/logros.txt`.
  - *Lista de reinos*.
  - *Etiquetas* de ciudad.
  - *Zoom pixel-perfect*: con vista general del mapa al alejarse.
- **Sonido y música**, sintetizados en el momento a partir de osciladores,
  ruido y filtros, sin un solo archivo de audio:
  - *Efectos de mundo*: espadas, flechas, obras, derrumbes, truenos,
    meteoritos, terremotos, erupciones y lluvia. Suenan solo si ocurren a la
    vista, más flojos hacia los bordes y al alejar la cámara.
  - *Efectos de poderes*: cada poder suena distinto: pintar tierra o agua,
    sembrar, lava, fuego, criaturas, bendición, maldición, mutación, peste y
    sanación.
  - *Crónica*: avisos breves para lo importante: una ciudad fundada, una
    guerra declarada, una conquista, una paz, la muerte de un soberano, una
    era nueva, un desastre, una religión, un linaje o un monstruo.
  - *Ambiente*: mar, viento, pájaros, fuego, lluvia y enjambres, según lo que
    muestre la cámara, la altura y la era.
  - *Música generativa*: arpa, colchones, bajo, campanas y tambores. Un
    compositor escribe la partitura nota a nota con motivos y progresiones de
    acordes, y cambia de ánimo con el mundo: calma en paz, tensión cuando hay
    combates a la vista, pesar en eras duras y tras los desastres. Entre pieza
    y pieza deja silencios.
  - *Mezcla*: volumen general, de música, de efectos y de ambiente desde el
    altavoz de la barra superior. `V` lo silencia todo. Se guarda en
    `~/.local/share/orbis/sonido.txt`.
- **Ligero con el ordenador**:
  - *Fotogramas*: el diálogo del altavoz (Sonido y rendimiento) limita la
    imagen a 30 o 60 fotogramas por segundo (60 de serie) o la deja sin límite.
    Entre fotograma y fotograma el juego duerme en lugar de dibujar de más.
  - *Reposo*: en pausa y sin tocar nada durante un segundo, baja a 15
    fotogramas por segundo; vuelve al ritmo normal en cuanto se mueve el
    ratón o se pulsa una tecla.
  - *Simulación acotada*: el mundo dispone de unos milisegundos por
    fotograma, algo más a x32 y x64; en un mundo muy poblado avanza más
    despacio de lo pedido en lugar de acaparar el procesador, y la barra
    superior dice en rojo a qué velocidad va de verdad.
  - *Terreno sin prisas*: la hierba que crece se redibuja como mucho un par
    de veces por segundo en pantalla y cada dos segundos fuera de ella; lo
    que pinta el jugador aparece al instante.

## Cómo jugar

Necesitas Rust estable (1.85 o superior; el proyecto usa la edición 2024). En
Linux hacen falta las bibliotecas de X11 y OpenGL (`libGL`, `libX11`, `libXi`),
presentes en cualquier escritorio, y la de sonido ALSA para enlazar
(`sudo apt install libasound2-dev` en Debian y Ubuntu).

```bash
cargo run --release
```

Opciones útiles (`cargo run --release -- --help` las muestra todas):

| Opción | Efecto |
| --- | --- |
| `--seed N` | Semilla del mundo |
| `--size tiny\|small\|medium\|large\|huge` | Tamaño del mapa |
| `--shape continents\|pangea\|archipelago\|twins\|innersea\|lakes\|blank` | Forma de las tierras |
| `--map AJUSTE=N,...` | Ajustes del mapa, de 0 a 4 (2 es lo normal): `land`, `relief`, `warmth`, `wetness`, `woods`, `beasts` y `groups`. Con `peoples=humanos+mareños` se eligen los pueblos |
| `--new-world` | Abre el diálogo de mundo nuevo |
| `--empty` | Mundo sin pueblos iniciales (solo fauna) |
| `--years N` | Simula N años antes de empezar |
| `--load N` | Carga la partida de la ranura N |
| `--continue` | Sigue con el último mundo autoguardado |
| `--lineages` | Abre el árbol de linajes |
| `--lore` | Abre el árbol de saberes del mayor reino |
| `--books` | Abre los libros del mundo |
| `--languages` | Abre el árbol de las lenguas |
| `--wars`, `--battles`, `--honours`, `--relics` | Abre las guerras, las batallas, los generales y estandartes o las reliquias |
| `--plots`, `--bestiary`, `--forges`, `--blights` | Abre las crónicas en los complots, las bestias, las forjas o los males y despertares |
| `--layer NOMBRE` | Pinta el mapa por `reinos`, `culturas`, `fes`, `lenguas`, `casas` o `pueblos` |
| `--edit` | Abre el editor de pueblos sobre la mayor ciudad |
| `--possess` | Pone en tu mano a la fiera o el monstruo con más presas |
| `--stats` | Abre la historia en gráficas (con las rutas comerciales) |
| `--sound` | Abre el diálogo de sonido y rendimiento |
| `--fps N` | Fotogramas por segundo como máximo en esta sesión (0 = sin límite) |
| `--volume N` | Volumen general de esta sesión (0 a 100) |
| `--era NOMBRE` | Empieza en una era (`calma`, `sequia`, `tormentas`...) |
| `--season NOMBRE` | Avanza hasta mediados de una estación (`primavera`, `verano`, `otono`, `invierno`) |
| `--hour H` | Hora del día al empezar (de 0 a 24; `22` es de noche) |
| `--paused` | Empieza en pausa |
| `--routes` | Muestra las rutas comerciales |
| `--select-caravan` | Selecciona una caravana o un barco mercante |
| `--select-mage` | Selecciona a quien más sabe de magia |
| `--select-army` | Selecciona al general del mayor ejército |
| `--select-ruin` | Selecciona unas ruinas (las que se excavan, si hay alguna) |
| `--select-relic` | Selecciona a quien lleva un arma legendaria (u otra reliquia) |
| `--select-wonder` | Selecciona la ciudad de una maravilla |
| `--disaster NOMBRE` | Desata un desastre (`storm`, `meteors`, `quake`, `wildfire`, `eruption`, `locusts`, `golem`, `serpent`, `undead`, `embers`, `ogre`, `tornado`) |
| `--apply PODER:X,Y[:R]` | Aplica un poder al arrancar (útil para pruebas) |
| `--click X,Y` | Simula un clic en ese punto de la pantalla en el tercer fotograma (pruebas) |
| `--screenshot RUTA --frames N` | Guarda una captura tras N fotogramas y sale |
| `--audio` | Con `--screenshot`, carga y reproduce el sonido e imprime su estado |

### Controles

| Entrada | Acción |
| --- | --- |
| Clic izquierdo | Usar el poder elegido (mantener pulsado para pintar) |
| `Mayús` + clic (con *Copiar terreno*) | Copiar otro trozo de terreno |
| Clic derecho o rueda pulsada + arrastrar | Mover la cámara |
| Rueda, `Q` / `E` | Zoom |
| `WASD` / flechas | Desplazarse |
| `Espacio` | Pausa (también con los botones de tiempo de la barra inferior) |
| `1` – `7` | Velocidad del tiempo (x1, un día por segundo, a x64) |
| `L` | Leyes del mundo y cambio de era |
| `P` | Partidas guardadas |
| `B` | Árbol de saberes |
| `I` | Libros e idiomas |
| `J` | Guerras, batallas y generales |
| `G` | Linajes y genética |
| `T` | Historia en gráficas |
| `M` | Mostrar u ocultar el minimapa |
| `O` | Logros |
| `V` | Silenciar o activar el sonido |
| `C` | Mostrar u ocultar las rutas comerciales |
| `F5` / `F9` | Guardado y carga rápidos (ranura 1) |
| `[` / `]` | Tamaño del pincel |
| `Tab` | Siguiente categoría de poderes |
| `K` | Mostrar u ocultar fronteras |
| `Mayús+K` | Siguiente capa del mapa (reinos, culturas, fes, lenguas, casas, pueblos) |
| `U` | Crónicas: complots, bestias, forjas, males y despertares |
| `WASD`, `X`, `Esc` (poseyendo) | Mover a la criatura poseída, atacar al más cercano, soltarla |
| `R` | Lista de reinos |
| `F` | Seguir a la criatura o el barco seleccionados |
| `N` | Nuevo mundo |
| `Esc` | Herramienta de inspección / cerrar paneles |
| `H` / `F1` | Ayuda |
| `F12` | Captura de pantalla |

## Arquitectura

```
crates/
  sim/    orbis-sim: simulación sin gráficos, determinista a partir de la semilla
  game/   orbis: cliente con macroquad (render, interfaz, entrada)
```

**`orbis-sim`** no depende de nada externo:

- `worldgen`: relieve por ruido fractal con distribución por rangos, clima y
  vegetación. `GenParams` reúne los ajustes, y `preview` dibuja el mismo mapa
  en pequeño.
- `grid`: el mapa en estructura de arrays.
- `ecology`: crecimiento por *random ticks*, fuego y lava.
- `climate`: lo cálida que es cada casilla y los biomas que se ganan terreno.
  Las partidas de antes lo deducen de la latitud, la altura y los biomas.
- `frost`: el hielo sobre el agua. Su grosor va en `World` y se copia en la
  rejilla al cargar, como las vetas.
- `shaping`: muros, empalizadas, fosos, borradores, fronteras y trozos de
  terreno copiados.
- `geology`: erosión y vetas, también por *random ticks*. Una casilla solo pasa
  de tierra a agua, o al revés, si así no corta ni une tierras ni mares (basta
  mirar sus ocho vecinas).
- `ai`: percepción, decisiones y tareas de cada criatura.
- `path`: A* con presupuesto de nodos por tick y atajo en línea recta.
- `spatial`: rejilla de cubos para consultas de vecindad.
- `civ`: ciudades, oficios, construcción, reinos, diplomacia, asedios y rebeliones.
- `powers`: poderes divinos.
- `laws`, `era` y `disasters`: leyes del mundo, eras y desastres espontáneos.
- `season`: las cuatro estaciones y sus efectos. Se deducen del tick, sin
  guardar nada, así que las partidas siguen siendo compatibles.
- `traits` y `genetics`: catálogo de rasgos, herencia mendeliana, mutaciones,
  carácter aprendido y árbol de linajes con especiación.
- `defense`: torres de vigía, murallas y armas de los guerreros.
- `ruins`: las ruinas de las ciudades caídas, lo que guardan y las
  expediciones que van a excavarlas.
- `relics`: armas legendarias, coronas, reliquias sagradas y trofeos, su
  paradero y su historia de mano en mano.
- `smithy`: armas y defensas forjadas, con material, calidad, desgaste y
  obras maestras.
- `body`: cansancio, sueño y estados pasajeros de cada criatura.
- `nature`: las naturalezas de cada linaje y el ingenio de las bestias.
- `awakening`: bestias que despiertan como pueblos.
- `blight`: el mal de luna y la brasa viva.
- `bestiary`: tragatierras, avisperos, tronadores y bestias de leyenda.
- `plots`: complots que maduran en secreto.
- `possess`: la mano del jugador sobre una criatura.
- `edit`: lo que el editor de pueblos puede reescribir.
  Lo que llevan de cada criatura o de cada linaje va en tablas aparte,
  indexadas por la ranura de la criatura (con su generación) o el número del
  linaje, para no tocar el formato de `Unit` ni de `Lineage`.
- `war`: ejércitos, generales, estandartes, máquinas de asedio y batallas. Las
  batallas no se preparan: se anotan allí donde llueven bastantes golpes.
- `society`: casas, dinastías, culturas y sus costumbres.
- `religion`: profetas, religiones, dogmas, templos, conversiones y cismas.
- `politics`: opinión entre reinos, alianzas, vasallaje, tributo y complots.
- `lore`: saber, descubrimientos y edades de los reinos.
- `tongue`: idiomas, con su vocabulario, su deriva, su contagio y los nombres
  que dan.
- `books`: libros, copias, bibliotecas, traducciones y pérdidas.
- `heart`: ánimo, recuerdos, parejas, amistades, rencores, venganzas y fiestas.
- `magic`: el don, las seis artes y sus hechizos, los desbordes, y lo que cada
  reino hace con quien los lanza.
- `wonders`: las seis maravillas, sus obras y sus efectos.
- `crafts`: graneros (capacidad de la despensa) y talleres (herramientas y
  forja).
- `trade`: mercados, oro, rutas comerciales, caravanas y barcos mercantes
  (con su propio A* por tierra o por mar) y saqueos.
- `roads`: trazado, obras y desgaste de los caminos y puentes. Se planean con
  costes propios, que siguen lo ya abierto y rodean casas y campos. Un puente
  es, para el A*, un solo paso largo y recto sobre el agua.
- `history`: el anuario del mundo, una instantánea por año para las gráficas.
- `health`: enfermedades, contagio, letalidad e inmunidad.
- `sea`: puertos, barcas de pesca y naves que llevan colonos y ejércitos por
  mar. Usan el mismo A* que los caminantes, pero sobre agua, y las masas de
  agua se etiquetan para distinguir mares de lagos.
- `save`: formato de partida versionado (serde + postcard) con una cabecera
  ligera que permite listar ranuras sin cargar el mundo entero.

Un día son 20 pasos (*ticks*) y un año, 365 días: 7300 pasos. En cada paso se
mueven las criaturas, los barcos, las caravanas, el fuego y las tormentas;
el calendario (ciudades, reinos, guerras, plantas, fe, salud, eras e historia)
avanza en el primer paso de cada día y cuenta las fechas en días.

Las partidas se guardan en `~/.local/share/orbis/saves/` (o `$XDG_DATA_HOME`,
y su equivalente en macOS y Windows). El formato lleva versión. Los campos
nuevos van al final de `World`, y `save::MISSING` los rellena al leer partidas
del formato 17 en adelante; las anteriores no se pueden cargar.

**`orbis`** genera todo su arte al arrancar a partir de sprites definidos como
texto, empaquetados en un único atlas:

- *Terreno*: se hornea en texturas por bloques de 32×32 casillas (4 texels por
  casilla) que solo se rehacen cuando cambian. Además hay un mapa general de 1
  texel por casilla y capas translúcidas con los territorios.
- *Objetos*: se dibujan fila a fila para que lo cercano tape a lo lejano.
- *Interfaz*: es de modo inmediato, con una fuente bitmap propia de 5×7 con
  tildes y eñes.
- *Cielo*: `sky` lleva la hora del día y el aspecto de la estación.
  - *Noche*: oscurece el mundo con un material de mezcla multiplicativa y
    enciende las luces con uno aditivo, con brillos en bandas que encajan con
    el pixel art.
  - *Estaciones*: el aspecto se cuantiza en pocos pasos y el terreno solo se
    rehornea cuando cambia, primero los trozos visibles.
  - *Tiempo*: dibuja la nieve y las hojas que caen.
- *Sonido*: `synth` es un sintetizador fuera de línea (osciladores, cuerdas
  pulsadas Karplus-Strong afinadas con un paso todo, campanas FM, filtros de
  variable de estado, reverberación Schroeder y bucles sin costura). `sounds`
  describe cada efecto, ambiente y nota. `music` es el compositor generativo, y
  `audio` lo conecta con el mezclador de macroquad: sintetiza los efectos en un
  hilo aparte, en un cuarto de segundo, y los carga poco a poco sin frenar el
  arranque. La música la mezcla otro hilo compás a compás, con cada nota en su
  muestra exacta. Cada compás dura un número entero de búferes del mezclador,
  así que empieza justo donde acaba el anterior.

### Tests y herramientas

```bash
cargo test --workspace
# Simula sin ventana e imprime un resumen cada 5 años: años y semilla
cargo run --release -p orbis-sim --example headless -- 100 7
# CITIES=1 detalla cada ciudad; NOCIV=1 genera un mundo sin pueblos; NODISASTERS=1 los desactiva;
# NOFEEL=1 y NOFEUDS=1 apagan la vida emocional y las riñas; NOBRIDGES=1, los puentes; NOTONGUES=1 y NOBOOKS=1, los idiomas y los libros; NOSEA=1 prohíbe la navegación; NOEROSION=1 y NOMINERALS=1, la erosión y las vetas; NOMAGIC=1, la magia; NOARMIES=1, los ejércitos; NORUINS=1, las ruinas; NORELICS=1, las reliquias; NONEEDS=1, NOSTATES=1, NONATURES=1, NOAWAKENING=1, NOSMITHING=1, NOBLIGHTS=1, NOLEGENDS=1 y NOPLOTS=1, el cansancio, los estados, las naturalezas, los despertares, las forjas, los males, las bestias de leyenda y los complots (NONEW=1 apaga todo eso salvo los complots); NOFROST=1 y NOSPREAD=1, los hielos y los biomas que compiten (NOECO=1, los dos); SHAPE=archipelago|pangea|twins|innersea|lakes|blank cambia la forma del mapa; SIZE=512x352, su tamaño; MAP=land=3,warmth=0, sus ajustes;
# SOCIETY=1 imprime dinastías, casas, culturas y religiones al final
# TRADE=1 resume mercados, rutas, convoyes, oro y saqueos al final
# EARTH=1 cuenta cada 5 años las vetas, lo que se ha sacado de ellas y lo que el mar se lleva y devuelve
# ROADS=1 cuenta cada 5 años las casillas de senda y calzada, los puentes y las obras en curso
# CRAFTS=1 cuenta graneros, talleres, comida guardada y espadas de hierro
# LORE=1 muestra la edad y los saberes de cada reino
# FEEL=1 resume ánimo, parejas, amistades, rencores y venganzas
# PEOPLES=1 cuenta cada 5 años las ciudades, rebaños, campos, algas y casas sobre pilotes de cada pueblo
# LETTERS=1 muestra las lenguas, lo que habla y lee cada ciudad y todos los libros
# MAGIC=1 muestra lo que piensa de la magia cada reino y quién tiene el don
# WARS=1 muestra los ejércitos en pie y todas las batallas recordadas
# RUINS=1 cuenta las ruinas en pie, lo que guardan y las expediciones enviadas, perdidas y su botín
# RELICS=1 cuenta las reliquias hechas y perdidas, y cuenta la historia de cada una
# TALES=1 resume complots, bestias de leyenda, forjas, males, despertares y quién duerme
# WONDERS=1 dice dónde está cada maravilla, en pie o en obras
# GREP='ogro|guardián' imprime las líneas de la crónica que contienen esas palabras
CITIES=1 cargo run --release -p orbis-sim --example headless -- 40 7
# GENES=1 imprime el árbol de linajes y la frecuencia de cada rasgo;
# TRAIT=Albino dice dónde hay criaturas con ese rasgo
GENES=1 TRAIT=Albino cargo run --release -p orbis-sim --example headless -- 100 7
```

## Hoja de ruta

Lo hecho, lo pendiente y lo que se subió sin medir del todo está en
[docs/ESTADO.md](docs/ESTADO.md).
