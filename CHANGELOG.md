# Journal des versions

## v0.31.3 — Notifications discrètes aussi sur ordinateur

### Nouveautés
- **Masquer les notifications sur ordinateur** : Options ([O]) ›
  Notifications, Entrée pour passer de « toutes » à « alertes seules ». Les
  annonces d'achats, de déblocages et de succès ne s'empilent plus en haut à
  droite ; les alertes et les explications restent, et le journal garde
  tout. Sur Android, c'était déjà possible : Plus › Options › Notifications.
  Le réglage est sauvegardé avec la partie.

## v0.31.2 — Automatismes au calme pendant les défis

### Corrections
- **Plus de rafales d'« achat impossible »** : quand l'Atelier est scellé
  (univers ou défi du jour), les Constellations automatiques attendent au
  lieu de tenter le même achat jusqu'à 20 fois par seconde. Dans tous les
  cas, un automatisme s'arrête au premier échec.
- **Écran Automatismes** : un automatisme activé mais empêché par le défi ou
  l'univers en cours s'affiche « ◌ bloqué » en orange (terminal et Android).
  Il reste réglé et repart tout seul ensuite.
- **Constellations** : elles ne sont plus surlignées comme achetables quand
  l'Atelier est scellé.

## v0.31.1 — Classement remis d'aplomb

### Corrections
- **Classement en ligne** : la colonne Prestiges écrasait les pseudos (coupés
  en plein mot) et poussait « Temps de jeu » hors du cadre. Le premier palier
  reste en gras, les autres passent dessous en petit ; sur téléphone, seul le
  premier s'affiche et le tableau tient dans l'écran.

## v0.31.0 — Automatismes à la carte

### Nouveautés
- **Écran Automatismes** : tous les automatismes débloqués au même endroit,
  chacun activé ou mis en pause sans toucher aux autres — achat des
  générateurs, achat des améliorations, Filet à comètes, Constellations,
  Supernova, Big Crunch et Big Bang automatiques, pilote des flottes. Sur
  ordinateur : touche **[U]** (ou l'onglet « Automatismes »), [↑↓] puis
  [Entrée]. Sur Android : onglet **Améliorer › Auto**, un bouton par
  automatisme.
- **L'automate se règle en deux** : l'achat des améliorations peut être mis
  en pause tout en laissant l'achat des générateurs tourner (et inversement).
  [T] et le bouton « Auto » des Usines gardent la main sur les générateurs.

### Améliorations
- **Classement en ligne** : la colonne « Points » (un grand nombre opaque)
  laisse place aux prestiges en clair, par exemple « 17 Big Bang · 1 Big
  Crunch · 9 Supernovas ». L'ordre du classement ne change pas.

## v0.30.3 — Particules sous contrôle

### Équilibrage
- **Particules primordiales** : chacune multiplie toujours la production par
  10 jusqu'à 40, puis de moins en moins (×9 pour la 41e, ×3,3 pour la 50e,
  ×1,2 pour la 140e). Sans ce frein, les Big Bang s'enchaînaient toutes les
  quelques minutes après le Cœur de superamas et la production devenait
  infinie vers la fin de l'Acte II (simulation : 63e Big Bang, 39 h de jeu).
  Elle plafonne désormais autour de 10¹⁴⁰, même après plusieurs Genèses ; les
  actes arrivent au même moment.

## v0.30.2 — Sauvegarde à l'épreuve de l'infini

### Corrections
- **Sauvegarde perdue** : un nombre devenu infini (production énorme en fin
  d'Acte II) s'écrivait d'une façon que le jeu ne savait pas relire ; au
  lancement suivant, la sauvegarde était jugée illisible, mise de côté en
  `.bak` et une nouvelle partie commençait. Ces nombres sont maintenant
  enregistrés comme le plus grand nombre possible, et une sauvegarde déjà
  touchée se relit : `fonderie-stellaire --import` suivi du chemin du `.bak`
  la reprend.

## v0.30.1 — QR code en bas à gauche

### Améliorations
- Écran d'accueil sur ordinateur : le QR code du Play Store s'affiche en bas à
  gauche, sans cacher le titre ni l'invite.

## v0.30.0 — Play Store et fair-play

### Nouveautés
- **Play Store** : l'app Android y est publiée, avec ses nouveautés en
  français ; l'écran d'accueil sur ordinateur affiche un QR code vers sa fiche.
- **Clics automatiques** : cadence impossible, clics réglés comme une horloge
  ou sans pause pendant des heures font surchauffer la fonderie (récolte
  manuelle coupée 10 min, puis 1 h, puis 24 h). La touche maintenue n'est pas
  concernée.
- **Classement** : un joueur souvent signalé est marqué ⚠, son score divisé
  par deux s'il récidive (⚠½).

### Améliorations
- Les ordinateurs reçoivent une version en même temps que le Play Store.
- L'app Android se met à jour par le Play Store, plus par GitHub.

## v0.29.0 — Le Cosmos s'éveille

### Nouveautés
- **Cinématique de fin** à l'Éveil du Cosmos (environ 45 s) : la grille des
  mégastructures s'allume et bat comme un cœur, « LE COSMOS S'ÉVEILLE » en
  grandes lettres, puis le voyage acte par acte avec tes chiffres, le
  générique et un remerciement personnel.
- **Invitation à la Genèse** à la fin de la cinématique : « Découvrir la
  Genèse » ouvre la Cosmogonie sur la Genèse (sa page sur mobile), « Rester
  ici » revient au jeu. La cinématique se passe dès 5 s.

## v0.28.0 — Nouvelle Genèse

### Nouveautés
- **Nouvelle Genèse** : après l'Éveil du Cosmos, toute la partie recommence
  (Actes I à IV) contre des **Étincelles** (30, +1 par Clé, +1 par 2
  mégastructures, +1 par 10 chiffres de poussière). Chaque Genèse multiplie la
  production par 10, les fragments par 2 et raccourcit les attentes de 10 %,
  pour toujours. Succès, statistiques et Défi du jour sont gardés.
  Sur ordinateur, juste sous le Big Bang dans la Cosmogonie ; sur mobile, sa
  propre page sous la Cosmogonie.
- **Arbre de la Genèse** (13 nœuds) : achat et Supernova automatiques dès le
  départ, Grand Attracteur qui s'enchaîne seul (même jeu fermé), carte,
  reliques et Clés faciles de la partie précédente retrouvées, matière
  exotique ×3, attentes −25 %, hors-ligne renforcé, 3 particules au départ,
  5 recherches déjà faites, puis production ×100 (Genèse II) et fragments ×5
  (Genèse III).
- **5 nouveaux succès** (88 au total) : 1, 3, 5 et 10 Genèses, Genèse éclair.
- **Classement** : le nombre de Genèses passe avant tout le reste.

### Équilibrage
- À 2 h de jeu par jour : première partie en 32 jours, la 2e en 12 jours, les
  suivantes en 8 à 9 jours. En jeu continu : 9 jours, puis 7, puis 3 à 4.
- La Convergence attend la fin de l'Acte II.

## v0.27.0 — Le jeu continue sans toi

### Nouveautés
- **Rappels Android** : quand le jeu est fermé, le téléphone prévient à la fin
  d'une recherche, d'une étape du Grand Attracteur, d'une expédition, de la
  Convergence ou de l'Éveil, et quand les réserves hors-ligne sont pleines.
  Option « Rappels » dans Options pour les couper.
- **Automatismes pendant l'absence** : avec l'achat automatique et la
  Supernova automatique, les 8 premières heures d'absence se jouent à la
  vitesse hors-ligne (achats, Supernovas, Big Crunch…). Un résumé s'affiche au
  retour. À 2 h de jeu par jour, la partie complète passe de 34 à 32 jours.

### Améliorations
- Le délai entre deux Supernovas (univers difficiles) est sauvegardé, continue
  pendant l'absence et s'affiche dans l'en-tête.
- Clés des univers moyens : objectifs plus longs (8 à 12 Big Crunch).

## v0.26.0 — Quinze univers, choisis au Big Bang

### Nouveautés
- **15 univers parallèles** (10 nouveaux) en trois niveaux : 5 faciles au
  petit bonus, 5 moyens, 5 difficiles au gros bonus. Nouveaux : Brise
  stellaire, Ciel calme, Marée lente, Atelier scellé, Brume noire, Écho, Vide,
  Silence, Givre, Abîme.
- **L'univers se choisit au Big Bang** et reste jusqu'au suivant : le Big
  Crunch garde l'univers en cours.
- **Clés** : l'objectif compte les Big Crunch faits dans l'univers, parfois
  avec des Supernovas en un seul cycle (de 1 Big Crunch à 25 Big Crunch +
  15 Supernovas). Les univers difficiles ont des malus que la puissance ne
  compense pas : Supernovas espacées, particules ou matière noire sans effet,
  aucun automatisme.
- **Nouvelles récompenses de Clés** : clics ×2, Atelier moins cher, matière
  noire renforcée, Big Crunch dès 9 Supernovas, +1 particule par Big Bang.
- **2 nouveaux succès** : 10 et 15 Clés (83 au total).
- **Progrès** : Big Crunch, Big Bang et avancement de la Clé en cours.
- **Prestiges automatiques visibles** : une Supernova, un Big Crunch ou un Big
  Bang automatique s'annonce dans le ciel.

### Équilibrage
- **Big Bang** dès 10 Big Crunch (au lieu de 15), 3 particules pour 10 Big
  Crunch (15 → 4, 20 → 6).
- À 2 h de jeu par jour : Clés faciles aux jours 8-9, moyennes aux jours
  9-10, difficiles aux jours 12-15 ; partie complète en 34 jours.

### Corrections
- **Big Crunch automatique** : il n'empêche plus de gagner les Clés.
- **Mobile** : les gerbes des paliers et des succès ne s'affichent plus
  par-dessus les autres pages que la Fonderie.

## v0.25.1 — Réglages gardés, écran dégagé

### Améliorations
- **Quantité d'achat** : le choix (×1, ×10, ×25, palier, max) est gardé
  d'une session à l'autre, et l'achat automatique suit le même réglage.
- **Mobile** : nouvelle option « Notifications » dans Options pour masquer
  les annonces d'achats et de déblocages qui couvraient les boutons. Les
  alertes utiles restent affichées : comètes, événements, refus,
  synchronisation, mises à jour.

## v0.25.0 — Des succès jusqu'au bout, des événements renouvelés

### Nouveautés
- **26 nouveaux succès** (81 au total), répartis sur les actes II à IV :
  Big Crunch cumulés (3, 50, 250, 1 000), Big Bang (5, 10, 25, 80),
  10 Supernovas, étapes du Grand Attracteur, 5 recherches, expéditions
  (10, 25, 50), reliques (8 différentes, une épique, une légendaire),
  10 Éclats, événements (5, 25), mégastructures (5, 10), matière exotique
  (100, 500) et 7 Défis du jour. À 2 h de jeu par jour, on ne passe plus
  jamais plus de 2 jours sans nouveau succès (contre 8 auparavant).
- **12 nouveaux événements cosmiques** (20 au total), dont 4 réservés à
  l'Acte IV qui rapportent de la matière exotique.

### Améliorations
- **Événements** : aucun ne revient avant que tous les autres disponibles
  soient passés.
- **Laboratoire** : les recherches à 1 ✶ durent 30 min, celles à 2 ✶ 1 h.
  Elles aident dès les premiers Big Crunch.

### Corrections
- **Laboratoire complet** demandait 12 recherches sur 15 : il les demande
  maintenant toutes.
- Les succès de Big Crunch comptent tous les Big Crunch de la partie, pas
  seulement ceux depuis le dernier Big Bang.

## v0.24.0 — Moins de répétition, moins d'attente

### Nouveautés
- **Laboratoire** : trois nouvelles recherches.
  - **Effondrement automatique** (3 ✶) : le Big Crunch se déclenche dès qu'il
    est possible, dans l'univers en cours (jamais pendant un Défi).
  - **Big Bang automatique** (4 ✶) : le Big Bang se déclenche à 15 Big Crunch,
    une fois le premier fait à la main.
  - **Horloge du vide** (2 ✶) : toutes les attentes en temps réel −30 %
    (recherches, Grand Attracteur, expéditions, Convergence, Éveil).

### Équilibrage
- **Attentes divisées par deux** : Grand Attracteur 54 h au total (au lieu de
  108 h), Convergence 24 h (au lieu de 48 h), Éveil du Cosmos 36 h (au lieu de
  72 h). Une partie complète passe d'environ 17 à 10 jours de jeu continu, et
  de 53 à 37 jours à 2 h par jour.

### Améliorations
- **Achat automatique** (Atelier) : il achète aussi les améliorations
  abordables, la moins chère d'abord. Après une Supernova, le cycle repart
  sans appuyer sur [A].
- **Reliques** : tant que la collection est incomplète, chaque trouvaille est
  une relique manquante. Plus de doublons qui font attendre la dernière.

## v0.23.0 — De vrais onglets sur ordinateur

### Améliorations
- **Onglets (ordinateur)** : les écrans de la barre d'onglets (Atelier, Défis,
  Laboratoire, Univers, Cosmogonie, Carte stellaire, Reliques, Mégastructures,
  Défi du jour, Infos, Options, Classement) ne s'ouvrent plus en fenêtre
  par-dessus la fonderie : ils remplacent ses panneaux, en pleine largeur,
  entre l'en-tête et la barre d'aide. Les confirmations, événements, menu et
  aide restent des fenêtres.
- **Petits terminaux** (moins de 30 lignes) : un onglet ouvert réduit l'en-tête
  à une ligne (onglets, poussière, production) pour garder toute la place.
- **Navigation** : depuis un onglet, la lettre d'un autre onglet l'ouvre
  directement ; la lettre de l'onglet courant ramène à la fonderie.
- Les notifications s'affichent en haut de l'onglet ouvert.

### Corrections
- **[O]** ne valide plus comme Entrée dans un écran : il ouvre (ou referme) les
  Options. Il reste « Oui » dans les confirmations.

## v0.22.0 — Big Crunch plus fluides, moins de batterie

### Équilibrage
- **Big Crunch** : le premier demande toujours 15 Supernovas, les suivants
  (après un Big Bang aussi) n'en demandent plus que 10. Du 1er au 10e Big
  Crunch : environ 7 h de jeu continu au lieu de 11 h 30.
- **Laboratoire de matière noire** : ouvert dès le premier Big Crunch (au lieu
  du 10e), la matière noire sert tout de suite. La Cosmogonie (Big Bang) s'ouvre
  toujours au 10e Big Crunch, avec les univers parallèles.

### Améliorations
- **Batterie (Android)** : au repos, le jeu passe à 10 images par seconde après
  5 s sans geste (hors grandes séquences) et la sortie audio se met en pause
  après 2 s de silence ; une image identique à la précédente n'est plus
  redessinée.
- **Ordinateur** : même cadence au repos et même pause de la sortie audio. Au
  repos, le jeu consomme environ 3,5 fois moins de processeur.
- **Site** : page d'accueil pour installer le jeu (Android, Windows, Linux,
  macOS, Docker) avec des captures ; le classement a sa propre page.

### Corrections
- **Site** : la page du classement restait bloquée sur « Chargement… ».
- **Cosmogonie** : l'écran annonçait une particule par tranche de 10 Big Crunch
  au lieu de 5.

## v0.21.0 — Prestiges rééquilibrés

### Équilibrage
- **Big Crunch** : la matière noire double la production à chaque Big Crunch
  (×2, ×4, ×8…) au lieu d'ajouter +100 % (×2, ×3, ×4…). Avec le Cœur de
  superamas, elle la triple (×3, ×9, ×27…).
- **Big Bang** : possible dès 15 Big Crunch (au lieu de 30). Il rapporte une
  particule primordiale par tranche de 5 Big Crunch sacrifiés (15 → 3, 20 → 4,
  30 → 6), et chaque particule multiplie la production par 10 (au lieu de
  +100 %). Le Big Bang reste une quasi remise à zéro, sans chute brutale.

### Améliorations
- **Défis** : pendant un Défi « sans amélioration » (et dans l'univers Désert
  ou un défi du jour qui les exclut), les améliorations ne sont plus affichées ;
  la liste indique « Interdites par la règle en cours ».

### Corrections
- **Classement** : les prestiges passent avant la collection. À acte égal, le
  classement compare les Big Bang, puis les Big Crunch, puis les Supernovas ; la
  collection et la poussière ne font que départager.

## v0.20.1 — Sons au volume multimédia

### Corrections
- **Android** : les sons suivent le volume multimédia du téléphone, comme dans
  les autres jeux ; ils ne se coupent plus en mode vibreur ou silencieux (l'option
  « Sons » du jeu les coupe).

## v0.20.0 — Sons du jeu, APK allégé

### Nouveautés
- **Sons**, générés par le jeu (aucun fichier audio) : « tic » de récolte (plus
  aigu en récolte continue), « pop » d'achat et mini-arpège pour un lot, accord
  égrené aux paliers et succès, glissando de comète, fanfare de Défi réussi, et
  une Supernova qui gonfle, éclate puis s'illumine au rythme de son animation.
  Options « Sons » et « Volume des sons ». Sur Android, silence en mode
  silencieux ou vibreur et en arrière-plan.

### Android
- **APK bien plus léger** : 16 Mo → moins de 5 Mo (code inutilisé retiré,
  bibliothèque du jeu optimisée pour la taille, APK pour les téléphones arm64,
  polices réduites aux caractères du jeu).

## v0.19.5 — Automate fidèle au mode d'achat, vibrations tactiles

### Nouveautés
- **Automate** : il suit le mode d'achat choisi. En ×10 ou ×25, il attend de
  pouvoir prendre le lot entier du générateur le plus rentable ; en PALIER, il
  complète le palier suivant ; en MAX, il prend tout ce qui est abordable.

### Corrections
- **Android** : les vibrations suivent le réglage « retour tactile » du
  téléphone (et non plus « vibrations multimédia », souvent coupé en mode
  vibreur ou silencieux).

## v0.19.4 — Vibrations perceptibles

### Corrections
- **Android** : les vibrations se sentent enfin. Elles utilisent les effets
  « clic » du téléphone (réglés par le constructeur) au lieu d'une impulsion
  trop courte et trop faible, et suivent le réglage « vibrations multimédia ».

## v0.19.3 — Fiches de confirmation sans crash

### Corrections
- **Android** : l'app ne plante plus en touchant « Lancer » sur un Défi ou le
  bouton Supernova. Pendant que la fiche de confirmation montait du bas de
  l'écran, son texte pouvait être dessiné sous l'écran selon le moment où
  tombait l'image.

## v0.19.2 — Récolte continue équitable

### Corrections
- **Récolte continue** (Espace ou doigt maintenu) : exactement **10 récoltes
  par seconde**, quels que soient les images par seconde ou la vitesse de
  répétition du clavier. Avant, une récolte qui tombait entre deux images était
  perdue : environ 9 par seconde à 60 images/s, 8,5 à 30 et 7,5 à 15. Une
  touche relâchée ne se rattrape pas.

## v0.19.1 — Mise à jour Android en un geste

### Nouveautés
- **Android** (APK de GitHub) : au lancement, une fenêtre annonce la nouvelle
  version avec **Télécharger** (lien direct de l'APK), *Nouveautés* et *Plus
  tard* ; toucher la version dans *Plus › Sauver* la rouvre. Rien ne change
  pour la version du Play Store.

### Corrections
- **Défis** : lancer un Défi alors qu'une Supernova est à prendre la
  déclenchait sans son animation ; elle se joue maintenant, et le Défi démarre
  au moment de l'explosion (ordinateur et Android).

## v0.19.0 — Navigation

### Nouveautés (ordinateur)
- **Barre d'onglets** sous le titre : Fonderie │ Prestige │ Cosmos │ Plus, avec
  la lettre de chaque écran et l'écran ouvert en doré. **`Tab`** /
  **`Maj+Tab`** passent à l'écran suivant / précédent.
- **Menu** sur **`Échap`** dans la fonderie : tous les écrans débloqués avec une
  ligne d'explication, l'aide et Quitter (`Q` quitte toujours directement).
- **Aide** sur **`?`** ou **`F1`** : toutes les touches, groupées. Rien de ce
  que tu n'as pas encore découvert n'y apparaît (ni dans la barre, ni dans le
  menu).
- La barre d'aide du bas s'adapte : écran ouvert, elle indique l'écran suivant
  et comment fermer.
- **Touches renommées**, plus faciles à retenir : Big Crunch **`K`** (au lieu
  de U), Reliques **`R`** (H), Options **`O`** (R ; « Oui » reste `O` dans les
  confirmations), Mégastructures **`B`** (bâtir, au lieu de W), Défi du jour
  **`J`** (jour, au lieu de Y). `←` / `→` changent de panneau (plus `Tab`) ;
  `j` / `k` ne sont plus des flèches et `b` n'achète plus.

### Corrections
- **Pendant ton absence** : après avoir repris la partie d'un autre appareil
  (synchronisation), la carte de l'écran titre parlait de l'absence de cet
  appareil ; elle donne maintenant l'absence de la partie reprise.

## v0.18.2 — Détail de la production

### Nouveautés
- **Détail de la production** dans l'écran `I` (ou *Plus › Progrès* sur
  Android) : chaque multiplicateur global avec sa valeur (matière noire,
  fragments, particules, Laboratoire, Constellations, Défis, succès…), la
  tempête solaire en cours et le total. Le clic en profite aussi : il rapporte
  une part de la production par seconde.

## v0.18.1 — Nouvelle partie synchronisée

### Nouveautés
- **Classement général** : à acte égal, les joueurs sont départagés par des
  **points** (progression × 1000, +100 par Big Bang, +10 par Big Crunch, +1 par
  Supernova), puis par la poussière récoltée. Les compteurs ✹ ✶ ✷ s'affichent
  sur le site et dans le jeu.
- **Android** (APK de GitHub) : le jeu prévient d'une nouvelle version ; *Plus
  › Sauver*, toucher la ligne de la version ouvre sa page pour télécharger
  l'APK. La version du Play Store reste mise à jour par le Play Store.

- **Mode d'achat PALIER** (`M`, ou le sélecteur des Usines sur Android) :
  achète juste ce qu'il faut pour atteindre le prochain palier de bonus (25,
  50, 100, 200… 500 exemplaires) ; ×1 → ×10 → ×25 → PALIER → MAX.

### Corrections
- **Big Crunch** : l'aperçu « Production ×… → ×… » (et l'animation) oubliait
  le Cœur de superamas (bonus de matière noire ×2) et annonçait un
  multiplicateur plus bas qu'en réalité. La production, elle, était juste.
- **Nouvelle partie** sur un appareil synchronisé : elle remplace la partie du
  relais et **tous les appareils liés** la reprennent à leur prochaine
  synchronisation (l'ancienne partie reste en `.bak`). Avant, l'appareil
  quittait le lien et les autres gardaient l'ancienne partie.
- **Classement** : après une nouvelle partie, la fiche repart de zéro (pseudo
  conservé) ; un appareil encore sur l'ancienne partie ne peut plus l'écraser.
- **Android** : l'écran d'accueil invite à toucher l'écran (plus de « [Q]
  Quitter » ni d'« appuie sur une touche »).

## v0.18.0 — Classement en ligne

### Nouveautés
- **Classement** des fonderies synchronisées, sur le site du relais
  (https://fonderie-stellaire-sync.darthoit.eu/) et dans le jeu : tableau
  **général** (acte atteint, puis progression) et tableau du **Défi du jour**.
  - Facultatif : il faut une partie synchronisée et un **pseudo**, choisi dans
    la synchronisation (ordinateur : `N` ; Android : la ligne du pseudo).
  - Ordinateur : Options (`R`) → **Classement**, top 20, `←` / `→` pour passer
    du général au Défi du jour.
  - Android : *Plus* → *Sauver* montre le classement en haut, avec *Choisir un
    pseudo* et *Voir le site*.
  - Le jeu envoie une fiche de score signée (jamais ta partie, qui reste
    chiffrée) au lancement, toutes les 5 minutes, après chaque Défi du jour et
    à la fermeture.

### Équilibrage
- **Fragments de Supernova** : +1 % de production chacun (au lieu de +10 %),
  toujours en racine cubique au-delà de 5. Fin de l'Acte IV vers le **62e
  jour** à 3 h de jeu par jour (49e auparavant).

## v0.17.2 — Mise à jour automatique réparée

### Corrections
- **Mise à jour automatique (ordinateur)** : une nouvelle version n'est plus
  annoncée « à télécharger sur GitHub » pendant les minutes où ses binaires
  sont encore en cours de publication ; le jeu réessaie au lancement suivant.
  La version Android n'est plus publiée avant celle des ordinateurs.
- **Graphique de production** : il repart de zéro après chaque Supernova,
  Big Crunch et Big Bang, au lieu de garder la courbe du cycle précédent.
- Les notes de chaque version sur GitHub reprennent enfin ce journal.

## v0.17.1 — Android : pages mémoire de 16 Ko

### Corrections
- **Android** : l'application est compatible avec les appareils à pages
  mémoire de 16 Ko (exigence du Play Store). La bibliothèque JNA passe de la
  5.14.0 à la 5.17.0, dont la version x86_64 était la seule encore alignée
  sur 4 Ko.
- La CI vérifie désormais l'alignement de chaque bibliothèque native de l'APK.

## v0.17.0 — Synchronisation entre appareils

### Nouveautés
- **Synchronisation entre appareils**, sans compte : un **code de lien**
  (affiché en QR code) relie ton ordinateur et ton téléphone. Chaque appareil
  envoie sa partie au lancement, toutes les 2 minutes et à la fermeture, et
  reprend celle de l'autre si elle a été plus jouée (l'ancienne est gardée en
  `.bak`).
  - Ordinateur : Options (`R`) → **Synchronisation** ; ou
    `fonderie-stellaire --link CODE` / `--unlink`.
  - Android : *Sauver* → **Synchroniser entre appareils** (scan du QR code,
    sans autorisation caméra, ou code à taper).
- Les parties passent par un **relais** chiffré de bout en bout (`crates/relay`,
  relais officiel `fonderie-stellaire-sync.darthoit.eu`, ou le tien) : il ne
  voit jamais le code ni la partie.

## v0.16.0 — Acte IV, fin : le Cosmos vivant

### Nouveautés
- **Tes mégastructures dans le ciel** : chacune devient une étoile de sa
  couleur, reliée à ses voisines, en constellation au-dessus de la fonderie.
- **Éveil du Cosmos** : Cœur stellaire bâti, les six types présents et au
  moins 30 structures, lance-le avec `Entrée` sur le Cœur (écran `W`).
  **72 h en temps réel**, même jeu fermé ; pendant l'Éveil, on ne démolit
  plus. Ensuite : **fin de l'Acte IV**, production ×100, et le jeu continue.
- **Grand final** : un générique qui retrace toute ta partie, acte par acte,
  avec le temps de jeu de chaque grande étape.
- Statistiques : la fin de l'Acte IV rejoint les grandes étapes.
- **1 nouveau succès** (55 au total).

### Animations
- Pendant l'Éveil, une **vague de lumière** balaie la grille et la
  constellation du ciel ; une fois le Cosmos éveillé, elles scintillent aux
  **couleurs du spectre**.
- Le générique final s'ouvre sur une galaxie aux couleurs de l'Acte IV.

### Rythme (simulateur, 3 h de jeu par jour)
- Fin de l'Acte IV vers le **49e jour** (environ 7 semaines).

## v0.15.0 — Acte IV, partie 2 : le Défi du jour

### Nouveautés
- **Défi du jour** (touche `Y`, à l'Acte IV) : dix minutes dans un **univers
  de poche**, une partie vierge avec **deux règles tirées de la date**, les
  mêmes pour tous les joueurs ce jour-là (production ×3 mais générateurs plus
  chers, comètes ×5, aucune amélioration, entropie…). Le score est la
  poussière récoltée.
- Ta partie principale attend de côté et **continue d'avancer en temps réel**
  pendant le défi (recherches, chantiers, flottes, matière exotique) ; la
  sauvegarde la protège.
- Le **premier défi du jour** rapporte jusqu'à **12 ◈ de matière exotique**
  selon le score ; ensuite, on rejoue pour battre son **record du jour**.
- Un **code de score** (`FS<jour>-<score>-<contrôle>`) à partager.
- La touche `y` n'est plus un raccourci pour « oui » (`o` le reste).

### Animations
- Entrée et sortie de l'univers de poche par un **iris** lumineux qui s'ouvre
  depuis le centre de l'écran.
- Compte à rebours et score dans l'en-tête pendant le défi.
- **Carte du résultat** : le score défile, record du jour, récompense et
  code à partager, feux d'artifice.

## v0.14.0 — Acte IV, partie 1 : les Mégastructures

### Nouveautés
- **Acte IV** : après la Convergence, la **matière exotique** ◈ afflue, en
  temps réel et même jeu fermé.
- **Mégastructures** (touche `W`) : une grille de 9×5 où bâtir six
  structures. **Les voisines comptent** :

  | Structure | Effet | Voisinage |
  |---|---|---|
  | ◇ Collecteur | +1 matière exotique par heure | renforcé par les Relais |
  | ◆ Relais | — | +25 % pour chaque structure voisine |
  | ▲ Forge-monde | +25 % de production | ×1,5 à côté d'un Collecteur |
  | ★ Archive | +20 % de fragments | ×1,5 à côté d'une Forge-monde |
  | ◎ Phare | expéditions plus rapides et plus sûres | ×2 au bord de la grille |
  | ✶ Cœur stellaire (unique) | production ×1,5 par type voisin différent | — |

  Chaque exemplaire coûte plus cher que le précédent ; `D` démolit une
  structure (sans remboursement) pour réorganiser la grille.
- **3 nouveaux succès** (54 au total).

### Animations
- Grille animée : les liaisons entre structures voisines brillent (celles des
  Relais pulsent), la case visée palpite, une nouvelle structure apparaît
  avec un balayage lumineux et une onde ; feux d'artifice pour le Cœur.

### Rythme (simulateur, 3 h de jeu par jour)
- Cœur stellaire vers le 43e jour, 20 structures vers le 44e, grille complète
  vers le 53e.

## v0.13.0 — Bon retour, forgeron

### Nouveautés
- **Rapport d'absence** sur l'écran titre : la production de ton absence
  défile jusqu'à son total, puis chaque nouvelle s'écrit à son tour :
  expéditions rentrées, reliques trouvées, recherches et chantiers terminés,
  Convergence, événements manqués, succès débloqués.
- **Pilote automatique des flottes** (après 10 systèmes explorés, `A` sur la
  Carte stellaire) : les flottes repartent toutes seules, explorer d'abord puis
  prospecter. **Jeu fermé aussi** : elles enchaînent leurs voyages pendant
  ton absence.
- **Statistiques** en haut de l'écran Infos (`I`) : courbe de ta production
  sur toute la partie (échelle logarithmique), record de production, et temps
  de jeu de tes grandes étapes (1re Supernova, 1er Big Crunch, 1er Big Bang,
  fins d'actes).
- **Couleurs** dans les Options (`R`) : normales, **daltonien** (les verts
  deviennent bleus, les rouges orangés : plus de paires rouge/vert à
  distinguer) ou **contraste élevé** (texte plus clair, fonds plus sombres).
  Appliqué à tout l'écran, réglage sauvegardé.

## v0.12.2 — Barre d'aide contextuelle

> La v0.12.1 n'a pas été publiée (échec de la CI) : son contenu est ici.

- La barre du bas **n'affiche plus que les actions possibles maintenant** :
  `[C] Comète !` quand une comète passe, `[Z] Événement !` quand un dilemme
  attend, `[P] Nova` quand une Supernova rapporte, `[U] Crunch` quand le Big
  Crunch est possible, `[A] Tout` quand une amélioration est abordable, et
  l'Atelier, les Défis, le Labo, les univers, la carte ou les reliques une fois
  débloqués. Les autres touches marchent toujours.
- Une action qui vient d'apparaître **brille un instant** ; les urgences
  (comète, événement) restent mises en évidence.
- `[S] Sauver` et `[F] Effets` quittent la barre (sauvegarde automatique,
  effets dans les Options `[R]`) : les touches restent actives.

## v0.12.0 — Acte III, fin : Événements cosmiques et Convergence

### Nouveautés
- **Événements cosmiques** : à l'Acte III, toutes les 2 à 4 h de jeu, un
  dilemme se présente (signal d'une civilisation, tempête de plasma, comète
  géante, épave ancienne, pulsar emballé, trou de ver, marchand d'étoiles,
  supernova voisine). Chaque choix a ses conséquences : production ou
  fragments multipliés pendant un temps, gains immédiats, reliques, flottes
  accélérées… certains sont **risqués** (chance affichée, et ce qui arrive
  sinon). On a 1 h pour répondre ; `Z` pour revenir à l'événement.
- **Convergence** : carte complète et 16 reliques réunies, on la lance depuis
  la Fonderie sur la Carte stellaire. **48 h en temps réel** (même jeu fermé),
  puis **fin de l'Acte III**, avec son générique. Ensuite, la production est
  multipliée par 10, et les reliques légendaires restent à chasser.
- **3 nouveaux succès** (51 au total), toujours triés par difficulté.
- **Options** : nouveau réglage **60 images par seconde** (60, 30, 20 ou 15).
  La touche `R` (Options) est maintenant toujours affichée dans la barre
  d'aide.
- **Sauvegarde chiffrée et signée** : elle n'est plus lisible en clair, et une
  sauvegarde modifiée à la main est refusée (mise de côté en `.bak`, nouvelle
  partie). Les anciennes sauvegardes en clair sont reprises puis réécrites
  chiffrées.

### Animations
- **Événement** : la fenêtre descend du haut de l'écran avec un rebond, son
  titre se décrypte comme un signal capté, sa bordure palpite.
- **Fin de l'Acte III** : convergence en spirale aux couleurs de la carte,
  galaxie qui s'ouvre, générique avec les chiffres de ta partie.

### Corrections
- Le renvoi à la ligne garde le retrait des lignes indentées.
- Le symbole des événements occupait deux colonnes dans certains terminaux :
  remplacé par `✹`.

### Rythme (simulateur, 3 h de jeu par jour)
- **Fin de l'Acte III vers le 40e jour.**

## v0.11.0 — Acte III, partie 2 : les Reliques

### Nouveautés
- **Reliques** (touche `H`) : 16 reliques réparties en **4 ensembles**
  (Forgeron, Voyageur, Éclipse, Origines), chacune en **4 raretés**
  (commune, rare, épique, légendaire, de ×1 à ×4 sur son effet). Effets :
  production, fragments, clics, hors-ligne, comètes, vitesse et réussite des
  expéditions.
- Les expéditions réussies rapportent une relique **une fois sur deux** ; les
  systèmes dangereux donnent plus souvent des reliques rares.
- **Prospection** : renvoyer une flotte vers un système déjà exploré, plus
  vite et plus sûrement, pour une relique à coup sûr.
- **3 à 5 emplacements** (+1 à 10 systèmes explorés, +1 à la carte
  complète). **Bonus d'ensemble** avec 3 reliques du même ensemble :
  production ×1,5 (Forgeron), expéditions plus rapides et plus sûres
  (Voyageur), hors-ligne +25 % (Éclipse), production ×2 (Origines).
- Un **doublon** devient un **Éclat** : +1 % de production chacun, pour
  toujours. Une relique trouvée à une rareté supérieure remplace l'ancienne.
- **3 nouveaux succès** (48 au total).

### Animations
- **Relique trouvée** : une carte se retourne au centre de l'écran (même
  par-dessus la Carte stellaire), bordée de la couleur de sa rareté, traversée
  par un reflet. Une relique épique s'entoure d'étincelles ; une légendaire a
  une bordure arc-en-ciel qui tourne et des feux d'artifice. Plusieurs
  reliques s'affichent l'une après l'autre.

### Rythme (simulateur, 3 h de jeu par jour)
- Collection complète vers le **41e jour** (les raretés supérieures restent
  à chasser ensuite).

## v0.10.0 — Acte III, partie 1 : la Carte stellaire

### Nouveautés
- **Carte stellaire** (touche `X`, à l'éveil du Grand Attracteur) : une carte
  de 24 systèmes, **générée pour chaque partie**, reliés par des routes de
  plus en plus lointaines. Un brouillard cache ce qui n'est pas encore à
  portée.
- **Expéditions** : envoie des flottes explorer les systèmes voisins, en
  **temps réel** (de 2 h à une dizaine d'heures, même jeu fermé). Le danger
  (de ◆ à ◆◆◆◆◆) rallonge le voyage et baisse la chance de succès, mais
  augmente la récompense. Une expédition ratée revient les cales vides.
- **Récompenses permanentes** selon le type de système :

  | Système | Récompense |
  |---|---|
  | ✦ Nébuleuse | production +10 % (×danger) |
  | ★ Amas d'étoiles | fragments +10 % (×danger) |
  | ● Trou noir | +2 h de plafond hors-ligne (×danger) |
  | ◎ Pulsar | comètes plus fréquentes |
  | ▲ Civilisation | une flotte de plus |
  | ◈ Anomalie | des heures de production d'un coup |

- 2 flottes au départ, 4 avec les deux Civilisations.
- **3 nouveaux succès** (45 au total).
- **Succès triés par difficulté** dans l'écran Infos, du plus facile au plus
  difficile (ordre mesuré avec le simulateur).

### Animations
- Carte qui s'ouvre en fondu sur un ciel étoilé, **brume** qui ondule au-delà
  des systèmes à portée, **éclats dorés qui circulent** sur les routes
  explorées, réticule qui palpite autour du système visé.
- **Flottes** visibles en route, avec leur traînée, du système de départ à
  leur cible.
- Exploration réussie : **onde lumineuse** aux couleurs du système, feux
  d'artifice et notification.

### Corrections
- La CI de la v0.9.1 échouait (règle d'architecture) : l'export et l'import
  de sauvegarde passent dans la couche infrastructure.

### Rythme (simulateur, 3 h de jeu par jour)
- Fin de l'Acte II vers le 26e jour, **Carte stellaire complète vers le
  35e jour**.

## v0.9.1 — Options, simulateur et macOS

### Nouveautés
- **Options** (touche `R`) : images par seconde (30, 20 ou 15, pour les
  terminaux lents), effets réduits, emplacement de la sauvegarde, et
  **Recommencer une nouvelle partie**. L'effacement demande une double
  confirmation, puis l'écran se consume de haut en bas, avec un front de
  braises, avant de revenir à l'écran titre d'une partie neuve. Les réglages
  sont gardés.
- **Exporter / importer sa sauvegarde** : `fonderie-stellaire --export fichier`
  puis `--import fichier` (sur un autre ordinateur, par exemple). La
  sauvegarde remplacée est mise de côté en `.bak`.
- **Binaires macOS** (Intel et Apple Silicon), installables avec le script
  `install.sh` et mis à jour automatiquement comme les autres.
- **Simulateur d'équilibrage** : `fonderie-stellaire --simulate` rejoue une
  partie entière avec le vrai moteur du jeu et affiche quand chaque étape est
  atteinte ; `--simulate 3` simule un joueur qui joue 3 h par jour.

### Changements
- Les **mises à jour automatiques ne peuvent plus être désactivées**
  (`--no-update` et `FONDERIE_NO_UPDATE` retirés). Dans l'image Docker, le jeu
  signale la nouvelle version et on met l'image à jour avec `docker pull`.

### Équilibrage (mesuré avec le simulateur)
- Les **Clés d'univers** tombaient toutes en une journée : leurs objectifs
  passent à 25 Supernovas (Gravité forte, Nuée, Désert), 23 (Temps dilaté) et
  28 (Entropie). Elles s'étalent maintenant sur une bonne semaine.
- Rythme mesuré pour un joueur qui joue **3 h par jour** : 1re Supernova en
  1 h, 10e Big Crunch au 5e jour, les 5 Clés entre le 5e et le 14e jour,
  1er Big Bang au 14e jour, **fin de l'Acte II vers le 26e jour**.

## v0.9.0 — Acte II, fin : le Big Bang et le Grand Attracteur

> **Remise à zéro des sauvegardes.** L'équilibrage a trop changé pour garder
> les parties en cours : au premier lancement, un message prévient le joueur
> et l'ancienne partie est effacée (les réglages, comme les effets réduits,
> sont conservés).

### Nouveautés
- **Cosmogonie** (touche `G`, dès le 10e Big Crunch) : un écran qui réunit le
  Big Bang, la forge primordiale et le Grand Attracteur.
- **Big Bang** (30 Big Crunch) : 3e niveau de prestige. Les Big Crunch et tout
  le niveau Supernova repartent de zéro contre des **particules
  primordiales ✷** (une par tranche de 10 Big Crunch). Chaque particule donne
  **+100 % de production** et **+25 % de fragments**, pour toujours, même une
  fois dépensée. Le Laboratoire, les Clés d'univers, les forges et le Grand
  Attracteur sont conservés.
- **Forge primordiale** : 3 générateurs de fin de jeu à forger avec des
  particules (1, 2 puis 3) : Forge à neutrons, Tisseur de réalités, Conscience
  cosmique. Une fois forgés, ils sont présents dans tous les cycles.
- **Grand Attracteur** : 7 étapes payées en particules (23 au total) et
  construites **en temps réel**, même jeu fermé (108 h au total). Elles
  multiplient la production, les fragments, le hors-ligne (100 %) et la
  matière noire. La dernière étape, **l'Éveil**, clôt l'Acte II.
- **3 nouveaux succès** (42 au total).

### Équilibrage
- **Bonus des Supernovas revu à la baisse** : toujours +10 % par fragment
  jusqu'à 5, puis une croissance en racine cubique au lieu de la racine
  carrée. Exemples : 40 fragments donnent +100 % (au lieu de +141 %),
  625 fragments +250 % (au lieu de +559 %), 120 000 fragments +1 450 %
  (au lieu de +7 900 %).

### Animations
- **Big Bang** : l'écran entier est aspiré en spirale vers un point, un
  silence où ce point palpite de plus en plus vite, puis un éclair blanc. Des
  ondes de choc partent ensuite aux couleurs du spectre, des débris filent dans
  toutes les directions, et une nébuleuse et des étoiles naissent. Enfin,
  « BIG BANG » se décrypte en arc-en-ciel avant l'annonce des particules.
- **Fin de l'Acte II** : les étoiles convergent en spirale, un éclair doré
  annonce une galaxie immense qui s'ouvre et tourne, puis le générique défile
  avec les chiffres de ta partie.
- **Le Grand Attracteur dans le ciel** : une galaxie à deux bras autour d'un
  cœur doré, qui grandit à chaque étape. L'étape en chantier se dessine en
  pointillés qui se remplissent, et une onde lumineuse salue chaque étape
  achevée.
- **Forge** : gerbe d'étincelles aux couleurs du générateur forgé.

### Lisibilité
- **Plus aucun texte coupé** : les descriptions, détails, notifications, le
  journal et toutes les fenêtres passent à la ligne au lieu d'être tronqués.
  Les fenêtres s'adaptent à leur contenu et gardent une taille fixe quand on
  change de sélection. Un test parcourt chaque écran à 4 tailles de terminal
  (de 80×24 à 160×48) et échoue au moindre texte coupé.
- Le panneau des améliorations **s'agrandit en douceur** quand il a le focus,
  pour afficher le détail complet.
- L'en-tête passe à une version plus compacte quand la place manque, au lieu
  de couper.
- Journal : les heures au-delà d'une heure de jeu s'affichent `111h06`.

### Confort
- **Redémarrage automatique après une mise à jour** : un bandeau compte à
  rebours (5 s), le jeu attend la fin d'une Supernova ou d'un Big Bang en
  cours, sauvegarde, puis se relance tout seul sur la nouvelle version.
- **Moins de saccades** : chaque image part en une seule écriture vers le
  terminal (au lieu de plusieurs), avec la mise à jour synchronisée quand le
  terminal la gère. Les mesures montrent moins de 2 ms par image : les
  ralentissements restants viennent du terminal, pas du jeu (`F3` affiche les
  temps d'image).

## v0.8.0 — Acte II, partie 2 : les Univers parallèles

### Nouveautés
- **Univers parallèles** (à partir du 10e Big Crunch) : chaque Big Crunch
  ouvre l'**écran des portails**, où l'on choisit les règles du cycle suivant.

  | Univers | Règles | Clé (objectif) | Bonus permanent de la Clé |
  |---|---|---|---|
  | Gravité forte | générateurs ×2 plus chers, production ×4 | 20 Supernovas | générateurs −25 % |
  | Temps dilaté | production ×0,5 en jeu, hors-ligne ×4 | 18 Supernovas | hors-ligne ×2, +24 h |
  | Nuée | comètes ×5 plus fréquentes, tempêtes 2× plus courtes | 20 Supernovas | pluie d'étoiles +50 %, comètes rares ×1,5 |
  | Désert | aucune amélioration, production ×10 | 20 Supernovas | production ×2 |
  | Entropie | production −1 %/min dans chaque cycle, fragments ×3 | 22 Supernovas | fragments ×1,5 |

- `V` pour consulter les univers et ses Clés à tout moment.
- **2 nouveaux succès** (39 au total) ; les Clés comptent dans la progression.

### Animations
- **Écran des portails** : carrousel de cartes avec un **vortex animé** par
  univers (bras en spirale, densité `· : ░ ▒ ▓ █`, couleurs propres). Les
  cartes arrivent en vol, glissent avec rebond, la carte choisie brille et
  tourne plus vite ; à la validation, le portail **s'ouvre jusqu'à engloutir
  l'écran** avant l'implosion du Big Crunch.
- **Big Crunch aux couleurs de la destination** : onde d'implosion et flash
  teintés, puis le vortex de l'univers s'ouvre derrière « BIG CRUNCH » et
  « Bienvenue dans l'univers : … ».
- **Cérémonie de la Clé** : deux anneaux en sens inverse s'ouvrent avec
  rebond autour d'une clé dessinée en blocs, traversée par un reflet ; nom et
  bonus écrits en machine à écrire, gerbe d'étincelles et feux d'artifice.
- **Le ciel reflète l'univers** : nébuleuse teintée, ciel **ralenti** dans le
  Temps dilaté et **accéléré** (soleil plus gros) en Gravité forte, étoiles qui
  **s'éteignent** et soleil qui se ternit avec l'Entropie, pluie d'étoiles
  filantes dans la Nuée. Chaque Clé ajoute un **anneau en orbite** autour du
  soleil, parcouru par une perle brillante.
- Badge de l'univers en cours sur la bordure de l'en-tête.

## v0.7.0 — Acte II, partie 1 : le Laboratoire

### Nouveautés
- **Laboratoire de matière noire** (`L`), ouvert au 10e Big Crunch. La matière
  noire devient dépensable (son bonus de production est conservé) dans
  12 **recherches en temps réel** : une à la fois, et elles **avancent même
  jeu fermé**. Durée totale : 68 h, coût total : 21 matières noires.

  | Section | Recherches |
  |---|---|
  | Automatismes (activables / en pause) | Filet à comètes, Constellations automatiques, Supernova automatique |
  | Conservation au Big Crunch | Mémoire de l'Atelier, Défis gravés, Départ lancé (3 Supernovas) |
  | Puissance | Toucher du vide, Densité I (×2), Densité II (×3), Écho stellaire (+50 % fragments), Horizon des événements (hors-ligne 100 %, 48 h), Aimant d'ombre (comètes rares ×2) |

- La recherche en cours s'affiche sur la bordure de l'en-tête, avec son temps
  restant ; la matière noire libre à côté du bonus.
- **2 nouveaux succès** (37 au total) ; les recherches comptent dans la
  progression.

### Équilibrage
- Le rythme du Laboratoire est fixé par la durée des recherches, et non par la
  vitesse des Big Crunch (qui s'accélèrent trop après le 10e pour servir de
  repère) : environ 3 jours, jeu fermé compris.

## v0.6.0

### Nouveautés
- **Big Crunch** (`U`) : le second niveau de prestige. Une fois 15 Supernovas
  atteintes (Multivers débloqué), on peut replier l'univers sur lui-même :
  - **remis à zéro** : Supernovas, fragments, Atelier, Constellations, Défis ;
  - **conservé** : succès, statistiques, comètes capturées, Récolte continue ;
  - **gagné** : 1 *matière noire* par Big Crunch, qui donne **production
    ×(1 + matière noire)** (×2, ×3, ×4…) et **+25 % de fragments** par
    matière noire.
- Confirmation détaillée (ce qui est perdu, gardé, gagné) et séquence plein
  écran en **implosion** : le soleil s'effondre, l'onde converge vers le centre,
  puis « BIG CRUNCH ».
- La matière noire s'affiche dans l'en-tête (`✶ 3 (×4)`) et sur l'écran titre.
- **3 nouveaux succès** (35 au total) : 1, 5 et 10 Big Crunch.

### Équilibrage
- Réglé par simulation pour atteindre **10 Big Crunch en environ 22 h de jeu
  actif** (quelques jours en comptant le hors-ligne) : le 1er arrive vers
  8 h 30, puis environ 4 h, 2 h 30, 1 h 45… jusqu'à environ 35 min.

## v0.5.0

### Nouveautés
- **Défis** (`D`) : un cycle joué avec une contrainte. Réussir l'objectif
  rapporte une récompense **permanente**. Lancer un Défi relance le cycle (une
  Supernova a lieu d'abord si elle rapporte des fragments) ; on peut
  l'abandonner à tout moment. Lancer et abandonner demandent une confirmation.

  | Défi | Contrainte | Objectif | Récompense | Débloqué après |
  |---|---|---|---|---|
  | Doigts liés | aucune récolte manuelle | 100 M | production ×1,25 | 1 Supernova |
  | Ascèse | aucune amélioration | 10 M | améliorations −25 % | 1 Supernova |
  | Minimaliste | Sondes, Drones, Moissonneurs seulement | 100 M | ces 3 générateurs ×3 | 1 Supernova |
  | Nuit noire | aucune comète | 1 Md | comètes 25 % plus fréquentes | 3 Supernovas |
  | Course contre la montre | objectif en moins de 15 min | 100 M | +1 fragment par Supernova | 5 Supernovas |

- Pendant un Défi, la bordure de l'en-tête montre son avancement (et le temps
  restant pour la Course).
- **Comètes rares** :
  - *Comète dorée* (10 %) : capturée, production ×77 pendant 7 s.
  - *Comète noire* (5 %) : capturée, +1 fragment permanent ; ratée, elle vole
    10 % de ta poussière.
  - Elles ont leurs couleurs, leur bannière et leur alerte.
- **4 nouveaux succès** (32 au total) ; les Défis comptent dans la progression.

## v0.4.0

### Nouveautés
- **Constellations** (dans l'Atelier, `E`) : 6 améliorations **à niveaux**,
  payées en fragments, dont le coût augmente à chaque niveau. Les fragments ont
  toujours une utilité, même une fois l'Atelier complet.
  - *Le Forgeron* : +20 % de production par niveau.
  - *La Main* : +1 % de la prod/s par clic, par niveau.
  - *La Comète* : tempête solaire +1× et pluie d'étoiles +25 %, par niveau.
  - *Le Sablier* : +2 h de production hors-ligne par niveau.
  - *La Nova* : +10 % de fragments par Supernova, par niveau.
  - *Le Bâtisseur* : générateurs 3 % moins chers par niveau.
- Chaque niveau de Constellation allume une étoile d'une constellation
  dessinée dans le ciel.
- **3 nouveaux générateurs** débloqués par les Supernovas : *Trou blanc*
  (1re Supernova), *Fabrique de quasars* (5e) et *Moteur à multivers* (15e),
  avec leurs 4 améliorations chacun.
- **4 nouveaux succès** (28 au total).

### Équilibrage
- Fin de l'emballement des Supernovas : jusqu'ici les fragments doublaient à
  chaque cycle et les cycles tombaient à moins d'une minute après ~4 h de jeu.
  - Le bonus des fragments reste de +10 % chacun jusqu'à 5 fragments, puis
    croît en racine carrée (40 fragments : +140 % au lieu de +400 %).
  - Chaque Supernova rend la suivante 25 % plus exigeante.
  - Résultat (simulation) : le début de partie ne change pas, et les cycles se
    stabilisent autour de 15–25 min ; le Multivers arrive vers 9 h de jeu.
- Les sauvegardes existantes sont conservées, mais leur bonus de fragments est
  recalculé avec la nouvelle courbe.

### Corrections
- La ligne mystère « ??? » reste visible quand la liste des générateurs remplit
  tout le panneau.

## v0.3.1

### Corrections
- La valeur d'un clic est de nouveau affichée dans l'en-tête au-delà du million.
- En 80 colonnes, la ligne des fragments ne fait plus disparaître la valeur d'un
  clic ni le mot d'échelle (« millions »…) : chaque ligne de l'en-tête a sa
  propre place.
- Les barres de progression des générateurs gardent toutes la même largeur,
  quels que soient le coût et le mode d'achat ; coûts et pourcentages alignés.

## v0.3.0

### Nouveautés
- **Atelier stellaire** (`E`) : 8 améliorations permanentes achetées avec les
  fragments de Supernova (Héritage, Poigne stellaire, Aimant à comètes, Tempête
  prolongée, Ingénierie frugale, Résonance, Automate, Nova dorée). Dépenser des
  fragments ne retire pas leur bonus de production.
- **Automate** : une fois acheté à l'Atelier, achète chaque seconde le
  générateur le plus rentable ; `T` pour l'activer ou l'arrêter.
- **Tout acheter** (`A`) : achète toutes les améliorations abordables, de la
  moins chère à la plus chère.
- **Progression** : pourcentage de complétion dans l'en-tête, et section
  « Progression » dans l'écran Infos (`I`) : générateurs, succès, Atelier,
  totaux récoltés, poussière restante avant le prochain fragment.
- **12 nouveaux succès** (24 au total).
- **Prochaine amélioration** : quand il n'y a rien à acheter, le panneau montre
  la prochaine amélioration et une barre de progression vers sa condition.
- **Journal défilable** avec `PgUp` / `PgDn`.

### Équilibrage
- Fragments : `floor(√(récolte du cycle / 10 M))` (au lieu de 100 M) et
  **+10 %** de production par fragment (au lieu de +5 %). La première Supernova
  rentable arrive vers 1 h 20 au lieu de plus de 3 h.
- « Récolte continue » est conservée après une Supernova.

### Corrections
- La sauvegarde automatique n'écrit plus dans le journal toutes les 30 s.
- La fonderie continue de produire pendant l'écran titre.
- Ajout du fichier `LICENSE` (MIT).
- Les notes de version de chaque release viennent maintenant de ce fichier.

## v0.2.0

### Nouveautés
- **Descriptions** : chaque générateur et chaque amélioration explique ce qu'il
  fait, avec son gain concret (« → +27/s »).
- **Écran Infos** (`I`) : succès obtenus ou non, et fonctionnement de chaque
  mécanique.
- **Mise à jour automatique** depuis les releases GitHub, appliquée au prochain
  lancement (`--no-update` pour la désactiver, `--version` pour l'afficher).
- **Récolte continue** : amélioration qui permet de maintenir `Espace`.
- **Panneau Production** : couleurs par système producteur, axes, tendance.
- Scripts d'installation en une ligne (Windows et Linux), image Docker sur
  `ghcr.io`.

## v0.1.0

Première version : 9 générateurs, améliorations, comètes, Supernova, 12 succès,
interface animée, sauvegarde et gains hors-ligne.
