# Journal des modifications

## 0.4.0 · 2026-12-08

- La partie projets de la page de réglages fonctionne comme celle de Jira : Projets avec Asana, Sans Asana replié, projets Asana ajoutés et retirés sur place, et une recherche qui trouve aussi les projets Asana pour en afficher un dans plusieurs projets Squadron ou tout un dossier
- La page de réglages indique dans combien de projets le bouton Asana s’affiche

## 0.3.0 · 2026-12-08

- Le bouton Asana n’apparaît que dans les projets liés à un projet Asana, nouveaux projets compris, sans rien masquer à la main
- Les boutons Masquer Asana quittent le panneau : retirez le dernier projet Asana d’un projet pour enlever son bouton

## 0.2.0 · 2026-12-08

- La vue d’ensemble et les notifications système se règlent désormais pour toute l’extension dans Paramètres › Extensions › Asana › « Où elle s’affiche »
- Les options « Afficher dans la vue d’ensemble » et « Notification système » de l’extension disparaissent : si vous en aviez désactivé une, désactivez-la à nouveau dans « Où elle s’affiche »
- « Afficher dans la vue d’ensemble » et « Notification système » restent des surcharges de chaque projet lié, pour écarter un seul projet ; vos surcharges existantes sont gardées
- Le bouton Asana d’un projet compte les notifications non lues des tâches de ce projet
- Nécessite Squadron 0.84.0 ou plus récent

## 0.1.0 · 2026-12-07

- Première version : les tâches de vos projets Asana à côté de vos agents, par section, en liste ou en tableau, en lecture seule
- Votre boîte de réception Asana dans Squadron, pour chaque compte et espace de travail, avec le lu et le non-lu gardés dans Squadron
- Envoyer une tâche à un agent, lancer un nouvel agent à partir d’elle, ou en faire une consigne avec Haiku
- Outils pour les agents : `asana_task`, `asana_attachment`, `asana_tasks` et `asana_search`
