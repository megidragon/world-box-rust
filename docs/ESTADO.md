# Estado de Orbis: lo hecho y lo pendiente

Al día a 17 de diciembre de 2026. El [README](../README.md) explica cómo funciona
cada cosa; aquí solo se lleva la cuenta de qué está hecho, qué falta y qué se
subió sin terminar de comprobar.

## Hecho

| Fecha | Área | Qué | Commit |
| --- | --- | --- | --- |
| 15-12 | Base | Simulación de criaturas, ciudades y reinos, y cliente en pixel-art | `0c8ebfe` |
| 15-12 | Mundo | Leyes, eras, desastres espontáneos y 6 ranuras de guardado | `5d51e61` |
| 15-12 | Vida | Rasgos hereditarios, genética y linajes | `69f6f66` |
| 15-12 | Mar | Puertos, barcas de pesca, colonias e invasiones | `fed6c26` |
| 15-12 | Guerra | Torres, murallas y armas | `7174b03` |
| 15-12 | Sociedad | Casas, dinastías y culturas | `623ca31` |
| 15-12 | Sociedad | Religiones, templos y cismas | `69bacd1` |
| 15-12 | Vida | Epidemias, contagio e inmunidad | `103ddef` |
| 15-12 | Desastres | Plagas de langosta | `425b241` |
| 15-12 | Criaturas | Gólems de roca y sierpes marinas | `35ac51c` |
| 15-12 | Reinos | Alianzas, vasallaje, tributo y complots | `a7a2058` |
| 15-12 | Interfaz | Gráficas de historia, minimapa y logros | `537dc7f`, `6ec8d59` |
| 16-12 | Sonido | Efectos, ambiente y música sintetizados | `d105e81` |
| 16-12 | Mundo | Estaciones, día y noche | `19d85a4` |
| 16-12 | Economía | Mercados, oro, rutas y caravanas | `a13d1ed` |
| 16-12 | Criaturas | Ciervos, cabras, dromedarios, zorros, águilas y esqueletos | `9b2b2ec` |
| 16-12 | Economía | Graneros y talleres | `d5c7d75` |
| 16-12 | Criaturas | Peces, ballenas, tiburones y cangrejos | `fb4d871` |
| 16-12 | Saberes | Descubrimientos y edades de los reinos | `cad648b` |
| 16-12 | Reinos | Seis maravillas | `d47c174` |
| 16-12 | Criaturas | Guardianes del bosque, aves de brasa y ogros | `63e8c21` |
| 16-12 | Mundo | Montañas, colinas y arena frenan el paso | `5d0b8c1` |
| 16-12 | Rendimiento | Límite de fotogramas y reposo en pausa | `baede79` |
| 16-12 | Mundo | Un día dura un segundo y un año, 365 días | `ff3c29c` |
| 16-12 | Partidas | Autoguardado y guardado al salir | `f53c803` |
| 16-12 | Poderes | Tornados, pólvora, cataclismos, clonar y editar rasgos | `d051176` |
| 16-12 | Mundo | Pantano, sabana, florido y radiante; los ocho biomas se pintan | `b77f5ac` |
| 17-12 | Economía | Caminos y calzadas | `72d3601` |
| 17-12 | Saberes | El doble de descubrimientos y árbol de saberes | `962e205` |
| 17-12 | Vida | Ánimo, familias, amistades y rencores | `1f2d6f5` |
| 17-12 | Economía | Puentes | `f449c54` |
| 17-12 | Sociedad | HUD nuevo y fichas | Los demás diálogos (linajes, edición, crónicas, leyes) conservan su diseño antiguo con los colores nuevos. Las fichas de barco, caravana y ruina no llevan pestañas. Sin probar en ventanas estrechas ni jugando |
| Idiomas y libros | `a2ba619` |
| 17-12 | Pueblos | Nívalos y mareños | `f853be0` |
| 17-12 | Mundo | Formas, tamaños y ajustes de mapa con vista previa | `f52cce0` |
| 17-12 | Mundo | Erosión y vetas que se agotan y vuelven | `25777e7` |
| 17-12 | Criaturas | Peces y lobos dejan de extinguirse | `d8355a2`, `fe26038` |
| 17-12 | Vida | Magia: el don, seis artes y reinos que la buscan o la temen | `70995fb` |
| 17-12 | Guerra | Ejércitos, generales, estandartes, máquinas de asedio y batallas con nombre | `21f574a` |
| 17-12 | Reinos | Ruinas con oro y libros enterrados, y expediciones que las excavan | `9ce18a2` |
| 17-12 | Reinos | Reliquias con historia: armas legendarias, coronas, reliquias de profetas y trofeos que pasan de mano en mano | `9ce18a2` |
| 17-12 | Vida | Cansancio y sueño, y catorce estados pasajeros (aturdido, en llamas, envenenado, asustado, enfurecido, inspirado...) | `caa5f26` |
| 17-12 | Vida | Naturalezas de linaje: doce, heredadas y ganadas según la tierra donde nace cada rama | `caa5f26` |
| 17-12 | Vida | Bestias que despiertan como pueblos: aullantes, hirsutos, madrigueros y raposos | `caa5f26` |
| 17-12 | Vida | Males que transforman: el mal de luna (lobizones) y la brasa viva (ascuas) | `caa5f26` |
| 17-12 | Guerra | Armas y defensas forjadas, con material, calidad, desgaste y obras maestras que se vuelven leyenda | `caa5f26` |
| 17-12 | Criaturas | Tragatierras, avisperos, tronadores y bestias de leyenda con nombre | `caa5f26` |
| 17-12 | Reinos | Siete complots que maduran en secreto | `caa5f26` |
| 17-12 | Poderes | Poseer una criatura, despertar un linaje y editar culturas, fes, lenguas, casas, naturalezas y nombres | `caa5f26` |
| 17-12 | Interfaz | Capas del mapa por reino, cultura, fe, lengua, casa y pueblo, y ventana de crónicas | `caa5f26` |
| 17-12 | Mapa | Muros, empalizadas y fosos a mano, copiar terreno, seis borradores selectivos y mover fronteras | `ba90c8c` |
| 17-12 | Ecología | Agua que se hiela y se pisa, y biomas que se ganan terreno según el clima | `ba90c8c` |
| 18-12 | Interfaz | HUD nuevo (propuesta A de `docs/hud`): fecha y fichas flotantes, menú, pestañas con icono y barra de poderes con descripción y minimapa | `023788f` |
| 18-12 | Interfaz | Fichas con retrato, pestañas y pie fijo; ventana de genes que edita cada copia (A y B) y muta al azar | sin subir |

## Pendiente

### Lo que aún separa a Orbis del género

Sale de comparar con el [catálogo de referencia](../reports/Funcionalidades%20y%20criaturas%20de%20WorldBox.md).
Solo se reutilizan mecánicas, nunca nombres, criaturas ni arte.

- **Observación:** comparar reinos lado a lado.
- **Necesidades:** sed, higiene u ocio, más allá del hambre y el sueño.
- **Equipo:** objetos que no son armas (herramientas, joyas, ropa).
- **Compartir:** exportar e importar mundos.

### Descartado

- Versión web.
- Multijugador.

## Subido sin comprobar del todo

Las pruebas de equilibrio son cortas a propósito: una ronda de unos 18 mundos
por novedad. Entre mundos iguales la población varía unos 150 habitantes, así
que las diferencias pequeñas no se distinguen del azar.

| Novedad | Qué no se sabe |
| --- | --- |
| Idiomas y libros | Tras los últimos ajustes no se volvió a medir si cuestan pueblos |
| Nívalos y mareños | Su agresividad se bajó al final y solo se miró a 30 años, no a 80 |
| Magia | En 6 archipiélagos quedaron 5 pueblos en vez de 5,5: pocos mundos para saber si es real |
| Ejércitos | A 80 años hay menos gente, 610 habitantes en vez de 695 en 12 continentes (−86 ± 81) y 529 en vez de 586 en 6 archipiélagos (−57 ± 86), con los mismos pueblos o más: puede ser azar o que las batallas maten de más |
| Ruinas y expediciones | No cuestan gente: +59 ± 50 habitantes en 12 continentes y −31 ± 55 en 6 archipiélagos a 80 años. Pero de 296 expediciones no se perdió ninguna y los muertos casi nunca se alzan: el peligro existe, pero apenas se ve |
| Reliquias | No cuestan gente: +3 ± 49 habitantes en 12 continentes y −6 ± 63 en 6 archipiélagos a 80 años, con 7 a 25 reliquias por mundo. No se midió si las coronas cambian de verdad las revueltas y los complots, ni si las reliquias de profetas extienden su fe |
| Sueño, estados, naturalezas, despertares, forjas, males y bestias de leyenda | A 80 años hay algo menos de gente: −49 ± 62 habitantes en 12 continentes y −87 ± 62 en 6 archipiélagos, con las mismas ciudades (+1,4 ± 2,1 y −1,8 ± 1,4). Puede ser azar o el precio de los peligros nuevos. La primera versión costaba la mitad de la población: una prueba con cada ley apagada por separado señaló al mal de luna (+72 ± 13 habitantes sin él, a 40 años) y a las bestias de leyenda (+53 ± 9), y un linaje entero de conejos despertaba de golpe con 500 miembros. Se rebajaron, pero tras el ajuste no se repitió la prueba ley a ley. Los complots nuevos iban en las dos versiones, así que de ellos esta prueba no dice nada |
| Hielos y biomas que compiten | No cuestan gente: +65 ± 63 habitantes en 12 continentes y +6 ± 47 en 12 archipiélagos a 80 años, con las mismas ciudades (−1,3 ± 1,9 y +1,0 ± 1,5). La primera versión helaba también las costas templadas, unas 4.000 a 5.000 casillas en lo más frío, y en los archipiélagos parecía restar gente (−141 ± 82 frente a solo apagar el hielo, en 6 mundos). Se endureció y ahora se hiela un tercio de aquello. Lo de apagar cada ley por separado no se repitió tras el ajuste, y no se midió si el hielo trae más guerras entre islas ni cuánto tardan en volver los biomas tras una era |
| Muros, fosos, borradores, fronteras y copiar terreno | Solo se probaron con pruebas automáticas y capturas: no se ha jugado una partida dibujando muros para ver cómo los rodean ejércitos, colonos y caravanas, ni si una ciudad encerrada se queda sin sitio para crecer |
