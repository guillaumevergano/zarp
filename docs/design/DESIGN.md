# VARP — Design « Céramique violet nuit » (A3)

Référence visuelle : `maquette-a3.html` (ouvrir dans un navigateur). Ce document décrit ce qu'il faut reproduire dans l'interface native de VARP (Rust / `warpui`). La maquette est une cible visuelle, pas du code à porter tel quel.

## Principe

- **Panneau latéral gauche clair** (verre dépoli lavande) : sessions groupées par état.
- **Panneau terminal droit sombre** (violet nuit) avec texte blanc.
- **Rose #FF0082** réservé aux éléments marquants : loaders, progression, prompt, bouton d'envoi, session qui attend l'utilisateur, jauge Claude.
- Fond de fenêtre lavande avec une grille fine (rappel du logo).

## Couleurs

### Fond de fenêtre
| Rôle | Valeur |
|---|---|
| Fond | `#E9E2FA` |
| Grille (pas 48 px, trait 1 px) | `rgba(91,52,184,0.09)` |

### Panneau gauche (clair)
| Rôle | Valeur |
|---|---|
| Fond panneau | `rgba(255,255,255,0.55)` + bordure `rgba(255,255,255,0.9)` |
| Texte principal | `#2A1F45` |
| Titres / nom de l'app | `#3B2370` (violet foncé) |
| Texte secondaire, libellés de groupe | `#5E5478` |
| Session active (fond) | `#FFFFFF` + ombre `0 4px 14px rgba(59,35,112,0.14)` |
| Session « Besoin de vous » | fond `#FFF0F7`, bordure `#FFC2E0`, texte d'état `#A3004F`, point `#FF0082` |
| Bouton « Nouvelle session » | fond `#E00072`, texte blanc (rose un cran plus foncé pour la lisibilité du texte) |
| Jauges : piste / Claude / Codex / semaine | `#EEE7FA` / `#FF0082` / `#5B34B8` / `#B9A3EC` |

### Panneau droit (sombre)
| Rôle | Valeur |
|---|---|
| Fond | `#2A1850`, bordure `#3C2670` |
| Texte principal | `#FFFFFF` |
| Texte secondaire (durées, chemins, raccourcis) | `#C9BCE8` |
| Séparateurs | `rgba(255,255,255,0.10)` |
| Bulle message utilisateur | `#5B3FA0`, texte blanc |
| Carte d'outil (Bash…) : fond / en-tête / bordure | `#321D5E` / `#3B2670` / `#47307A` |
| Texte monospace dans les cartes | `#EDE6FF`, prompt `❯` en `#C8B4FF` |
| Code inline | fond `#45307A`, texte `#E7DCFF` |
| Carte « en cours » | fond `rgba(255,0,130,0.08)`, bordure `rgba(255,0,130,0.45)` |
| Petit texte rose (liens, état en cours) | `#FF8CC4` (#FF0082 est trop sombre pour du petit texte sur ce fond) |
| Zone de saisie | fond `#321D5E`, bordure `#5A4390`, placeholder `#B8A8DD` |
| Prompt `❯`, bouton envoyer, loader, barre de progression | `#FF0082` |

## Typographie

- Interface : **DM Sans** (400, 500, 600, 700).
- Terminal, chemins, code : **JetBrains Mono** (400, 500, 600).
- Tailles : texte 15 px, secondaire 12–13 px, libellés de groupe 11 px en majuscules (espacement 1 px), titre de session 18 px gras.

## Formes

- Rayon des panneaux : 22 px. Cartes et sessions : 14 px. Boutons : 12 px. Pastilles d'état : arrondi complet.
- Espacement entre les panneaux et autour de la fenêtre : 16–20 px.
- Hauteur minimale des éléments cliquables : 44 px.

## Panneau gauche, de haut en bas

1. Boutons de fenêtre macOS.
2. Logo + nom de l'app + résumé (« 3 agents · 1 attend »).
3. Bouton « Nouvelle session » (⌘T).
4. Groupes de sessions par état, dans cet ordre : **Besoin de vous**, **En cours**, **Terminé**. Chaque ligne : indicateur d'état, nom, sous-titre (agent + activité), raccourci ⌘N.
   - En cours : anneau qui tourne (piste `#E4DAF7`, arc `#FF0082`).
   - Terminé : coche violette `#5B34B8`.
   - En pause : lune, texte `#5E5478`.
5. En bas : carte « Limites » avec deux jauges par fournisseur (fenêtre 5 h et semaine), alimentée par les anneaux de limites existants de HARP.

## Panneau droit

1. **En-tête** : nom de la session, chemin + agent + durée en monospace, pastille « En cours » (rose), pastille du mode de permissions.
2. **Conversation** :
   - Messages utilisateur en bulles à droite.
   - Réponses de l'agent avec un petit carré blanc contenant `>` en rose.
   - Appels d'outils regroupés en **cartes repliables** : en-tête (icône d'état, nom de l'outil, résumé, nombre de commandes et durée), corps avec les commandes, lien « Afficher la sortie (N lignes) ».
   - Activité en cours : carte rose avec anneau, libellé, durée/tokens et barre de progression fine.
3. **Zone de saisie** : prompt `❯` rose, champ, bouton d'envoi rose carré arrondi ; sous la zone, rappel des raccourcis (⇧⇥ mode, ⌃O déplier, Échap interrompre).

## Ce qui dépend de quoi

- **Couleurs du terminal** (fond, texte, couleurs ANSI) : réglables par un thème, voir `varp_ceramique_nuit.yaml`, intégré à Varp comme thème par défaut (`ThemeKind::CeramiqueNuit`) ; le fichier reste utilisable tel quel dans `~/.varp/themes/`.
- **Panneau latéral, groupes par état, carte Limites** : code de VARP (vertical tabs).
- **Cartes d'outils, bulles, zone de saisie** : l'affichage vient de Claude Code lui-même dans le terminal. Les reproduire suppose que VARP détecte et re-rende la sortie de l'agent, ce qui est un chantier à part. À traiter en dernier.
