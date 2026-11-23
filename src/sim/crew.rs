//! Équipages : conducteurs, contrôleurs et ingénieurs du bureau d'études,
//! leurs compétences et leur carrière.

use serde::{Deserialize, Serialize};

use crate::data::{Branch, CrewRules, GameData};

use super::actions::ActionError;
use super::world::World;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrewRole {
    /// Conducteur (mécanicien aux temps de la vapeur).
    Driver,
    /// Contrôleur (chef de train).
    Conductor,
    /// Ingénieur du bureau d'études : fait avancer les recherches.
    Engineer,
}

impl CrewRole {
    pub fn name(self) -> &'static str {
        match self {
            CrewRole::Driver => "Conducteur",
            CrewRole::Conductor => "Contrôleur",
            CrewRole::Engineer => "Ingénieur",
        }
    }

    /// Noms des trois compétences du métier.
    pub fn skills(self) -> [&'static str; 3] {
        match self {
            CrewRole::Driver => ["Conduite", "Économie", "Douceur"],
            CrewRole::Conductor => ["Accueil", "Contrôle", "Embarquement"],
            CrewRole::Engineer => ["Méthode", "Rigueur", "Polyvalence"],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrewMember {
    pub id: u32,
    pub name: String,
    pub role: CrewRole,
    /// Trois compétences de 0 à 1, dans l'ordre de `CrewRole::skills`.
    pub skills: [f64; 3],
    /// Kilomètres parcourus en service.
    pub km: f64,
    /// Train auquel l'équipier est affecté (jamais pour un ingénieur).
    pub train: Option<u32>,
    /// Spécialité d'un ingénieur : la branche de recherche où il excelle.
    #[serde(default)]
    pub branch: Option<Branch>,
}

impl CrewMember {
    pub fn average(&self) -> f64 {
        self.skills.iter().sum::<f64>() / 3.0
    }

    /// Salaire horaire à la première époque, selon le métier et la compétence.
    pub fn base_wage(&self, rules: &CrewRules) -> f64 {
        match self.role {
            CrewRole::Engineer => {
                rules.engineers.base_wage + rules.engineers.skill_wage * self.average()
            }
            _ => rules.base_wage + rules.skill_wage * self.average(),
        }
    }
}

/// Inscription à une session de formation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Enrollment {
    pub crew: u32,
    /// Prix payé à l'inscription, remboursé en cas d'annulation.
    pub paid: f64,
}

/// Session de formation programmée : un métier, une compétence, quelques places.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrainingSession {
    pub id: u32,
    pub role: CrewRole,
    /// Rang de la compétence travaillée, dans l'ordre de `CrewRole::skills`.
    pub skill: usize,
    /// Horloge du jeu au début et à la fin ; les inscrits sont absents entre les deux.
    pub start: f64,
    pub end: f64,
    pub enrolled: Vec<Enrollment>,
}

impl TrainingSession {
    pub fn started(&self, clock: f64) -> bool {
        clock >= self.start
    }

    pub fn has(&self, crew_id: u32) -> bool {
        self.enrolled.iter().any(|e| e.crew == crew_id)
    }

    pub fn skill_name(&self) -> &'static str {
        self.role.skills()[self.skill.min(2)]
    }
}

/// Compétences de l'équipage d'un train ; zéro là où personne n'est affecté.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct TrainCrew {
    pub driver: [f64; 3],
    pub conductor: [f64; 3],
    /// Vrai quand un conducteur est affecté : sans lui, le train ne part pas.
    #[serde(default)]
    pub has_driver: bool,
}

impl TrainCrew {
    pub fn driving(&self) -> f64 {
        self.driver[0]
    }
    pub fn economy(&self) -> f64 {
        self.driver[1]
    }
    pub fn care(&self) -> f64 {
        self.driver[2]
    }
    pub fn service(&self) -> f64 {
        self.conductor[0]
    }
    pub fn control(&self) -> f64 {
        self.conductor[1]
    }
    pub fn boarding(&self) -> f64 {
        self.conductor[2]
    }
}

/// Générateur déterministe (SplitMix64) : mêmes candidats pour un même arrivage.
fn next(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D4_9EB5_78E2_3D29);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

fn pick<'a>(list: &'a [String], seed: &mut u64) -> &'a str {
    if list.is_empty() {
        "?"
    } else {
        &list[(next(seed) * list.len() as f64) as usize % list.len()]
    }
}

impl World {
    /// Échelle des salaires : ils suivent la taille de l'économie de l'époque.
    pub fn wage_scale(&self, data: &GameData) -> f64 {
        let era = self.era(data);
        era.demand_mult * era.cost_mult
    }

    /// Salaire horaire actuel d'un équipier.
    pub fn wage_of(&self, data: &GameData, member: &CrewMember) -> f64 {
        member.base_wage(&data.crew) * self.wage_scale(data)
    }

    /// Prime à verser pour embaucher un candidat. La compagnie ne paie pas
    /// la prime de son tout premier conducteur ni de son premier ingénieur,
    /// pour pouvoir démarrer.
    pub fn hire_fee(&self, data: &GameData, member: &CrewMember) -> f64 {
        match member.role {
            CrewRole::Driver if self.drivers_hired == 0 => 0.0,
            CrewRole::Engineer if self.engineers_hired == 0 => 0.0,
            CrewRole::Engineer => self.wage_of(data, member) * data.crew.engineers.hire_fee_hours,
            _ => self.wage_of(data, member) * data.crew.hire_fee_hours,
        }
    }

    /// Secondes de jeu entre deux arrivages de candidats.
    fn candidates_period(data: &GameData) -> f64 {
        data.crew.candidates_every_min * 60.0 * data.balance.time_scale
    }

    /// Numéro de l'arrivage de candidats en cours (le premier vaut 1).
    pub fn candidates_batch_now(&self, data: &GameData) -> u64 {
        (self.candidates_elapsed() / Self::candidates_period(data)) as u64 + 1
    }

    /// Secondes de jeu écoulées depuis le point de départ des arrivages.
    fn candidates_elapsed(&self) -> f64 {
        (self.clock - self.candidates_anchor).max(0.0)
    }

    /// Secondes réelles avant le prochain arrivage de candidats.
    pub fn next_candidates_in(&self, data: &GameData) -> f64 {
        let period = Self::candidates_period(data);
        (period - self.candidates_elapsed().rem_euclid(period)) / data.balance.time_scale
    }

    /// Prix pour faire venir de nouveaux candidats sans attendre : une part
    /// de la trésorerie actuelle.
    pub fn candidates_reroll_cost(&self, data: &GameData) -> f64 {
        self.money.max(0.0) * data.crew.candidates_reroll_share
    }

    /// Paie pour renouveler aussitôt les candidats ; le compte à rebours du
    /// prochain arrivage repart de zéro. Renvoie la dépense.
    pub fn reroll_candidates(&mut self, data: &GameData) -> Result<f64, ActionError> {
        let cost = self.candidates_reroll_cost(data);
        self.pay(cost)?;
        self.candidates_anchor = self.clock;
        self.candidates_rerolls = self.candidates_rerolls.wrapping_add(1);
        self.candidates_batch = 0;
        self.refresh_candidates(data);
        Ok(cost)
    }

    /// Renouvelle la liste des candidats à chaque nouvel arrivage.
    pub(crate) fn refresh_candidates(&mut self, data: &GameData) {
        let batch = self.candidates_batch_now(data);
        if self.candidates_batch == batch {
            return;
        }
        self.candidates_batch = batch;
        let mut seed = batch.wrapping_mul(0xA24B_AED4_963E_E407)
            ^ ((self.prestige.resets as u64) << 48)
            ^ ((self.candidates_rerolls as u64) << 24);
        self.candidates = (0..data.crew.candidates_per_batch)
            .map(|i| {
                let role = if i % 2 == 0 {
                    CrewRole::Driver
                } else {
                    CrewRole::Conductor
                };
                // Le carré favorise les débutants : les très bons équipiers sont rares.
                let mut skill = || (0.1 + 0.85 * next(&mut seed).powi(2)).min(1.0);
                let skills = [skill(), skill(), skill()];
                let first = pick(&data.crew.names.first, &mut seed).to_string();
                let last = pick(&data.crew.names.last, &mut seed);
                CrewMember {
                    id: 0,
                    name: format!("{first} {last}"),
                    role,
                    skills,
                    km: 0.0,
                    train: None,
                    branch: None,
                }
            })
            .collect();
        // Les ingénieurs viennent après, plus rares, et jamais au-delà de ce
        // que permet la science de l'époque.
        let cap = self.engineer_skill_cap(data);
        for _ in 0..data.crew.engineers.per_batch {
            let mut skill = || (0.05 + 0.6 * next(&mut seed).powi(2)).min(cap);
            let skills = [skill(), skill(), skill()];
            let branch = Branch::ALL[(next(&mut seed) * 5.0) as usize % 5];
            let first = pick(&data.crew.names.first, &mut seed).to_string();
            let last = pick(&data.crew.names.last, &mut seed);
            self.candidates.push(CrewMember {
                id: 0,
                name: format!("{first} {last}"),
                role: CrewRole::Engineer,
                skills,
                km: 0.0,
                train: None,
                branch: Some(branch),
            });
        }
    }

    /// Reporte sur chaque train les compétences de l'équipage qui lui est affecté.
    pub(crate) fn sync_crew(&mut self) {
        for train in &mut self.trains {
            train.crew = TrainCrew::default();
        }
        let clock = self.clock;
        let absent: Vec<u32> = self
            .trainings
            .iter()
            .filter(|t| t.started(clock))
            .flat_map(|t| t.enrolled.iter().map(|e| e.crew))
            .collect();
        for member in &mut self.crew {
            let Some(train) = member
                .train
                .and_then(|id| self.trains.iter_mut().find(|t| t.id == id))
            else {
                member.train = None;
                continue;
            };
            // En formation : le poste est vide jusqu'à son retour.
            if absent.contains(&member.id) {
                continue;
            }
            match member.role {
                CrewRole::Driver => {
                    train.crew.driver = member.skills;
                    train.crew.has_driver = true;
                }
                CrewRole::Conductor => train.crew.conductor = member.skills,
                CrewRole::Engineer => {}
            }
        }
    }

    /// Plus haut niveau qu'un équipier de ce métier peut atteindre aujourd'hui.
    pub fn skill_cap(&self, data: &GameData, role: CrewRole) -> f64 {
        match role {
            CrewRole::Engineer => self.engineer_skill_cap(data),
            _ => 1.0,
        }
    }

    /// Plafond des compétences d'un ingénieur à l'époque actuelle.
    pub fn engineer_skill_cap(&self, data: &GameData) -> f64 {
        data.crew
            .engineers
            .skill_cap
            .get(&self.era)
            .copied()
            .unwrap_or(1.0)
    }

    /// Prix d'une formation dans une compétence, ou `None` si elle est déjà au
    /// plafond (la perfection, ou la limite de l'époque pour un ingénieur).
    pub fn training_cost(&self, data: &GameData, member: &CrewMember, skill: usize) -> Option<f64> {
        let level = *member.skills.get(skill)?;
        if level >= self.skill_cap(data, member.role) - 1e-9 {
            return None;
        }
        let rules = &data.crew;
        let mult = match member.role {
            CrewRole::Engineer => rules.engineers.training_cost_mult,
            _ => 1.0,
        };
        Some(
            rules.training_cost
                * mult
                * (1.0 + rules.training_cost_growth * level * level)
                * self.wage_scale(data),
        )
    }

    pub fn training(&self, id: u32) -> Option<&TrainingSession> {
        self.trainings.iter().find(|t| t.id == id)
    }

    /// Session (à venir ou en cours) où l'équipier est inscrit.
    pub fn enrolled_in(&self, crew_id: u32) -> Option<&TrainingSession> {
        self.trainings.iter().find(|t| t.has(crew_id))
    }

    /// Vrai si l'équipier est en ce moment en formation, donc absent de son train.
    pub fn in_training(&self, crew_id: u32) -> bool {
        self.enrolled_in(crew_id)
            .is_some_and(|t| t.started(self.clock))
    }

    /// Programme une session de formation ; elle commence `training_delay_h`
    /// heures plus tard. Renvoie son identifiant.
    pub fn schedule_training(
        &mut self,
        data: &GameData,
        role: CrewRole,
        skill: usize,
    ) -> Result<u32, ActionError> {
        if skill >= 3 {
            return Err(ActionError::UnknownTraining);
        }
        let rules = &data.crew;
        let start = self.clock + rules.training_delay_h * 3600.0;
        let duration = match role {
            CrewRole::Engineer => rules.engineers.training_duration_h,
            _ => rules.training_duration_h,
        };
        self.next_training_id += 1;
        self.trainings.push(TrainingSession {
            id: self.next_training_id,
            role,
            skill,
            start,
            end: start + duration * 3600.0,
            enrolled: Vec::new(),
        });
        Ok(self.next_training_id)
    }

    /// Ce qui empêche d'inscrire cet équipier à cette session, argent mis à part.
    pub fn enroll_blocker(
        &self,
        data: &GameData,
        session: u32,
        crew_id: u32,
    ) -> Option<ActionError> {
        let Some(t) = self.training(session) else {
            return Some(ActionError::UnknownTraining);
        };
        let Some(member) = self.crew_member(crew_id) else {
            return Some(ActionError::UnknownCrew);
        };
        if t.started(self.clock) {
            return Some(ActionError::TrainingStarted);
        }
        if member.role != t.role {
            return Some(ActionError::WrongRole);
        }
        if self.enrolled_in(crew_id).is_some() {
            return Some(ActionError::AlreadyEnrolled);
        }
        if t.enrolled.len() >= data.crew.training_seats as usize {
            return Some(ActionError::TrainingFull);
        }
        if self.training_cost(data, member, t.skill).is_none() {
            return Some(ActionError::MaxLevel);
        }
        None
    }

    /// Inscrit un équipier à une session à venir ; renvoie le prix payé.
    pub fn enroll(
        &mut self,
        data: &GameData,
        session: u32,
        crew_id: u32,
    ) -> Result<f64, ActionError> {
        if let Some(blocker) = self.enroll_blocker(data, session, crew_id) {
            return Err(blocker);
        }
        let skill = self.training(session).map_or(0, |t| t.skill);
        let cost = self
            .crew_member(crew_id)
            .and_then(|m| self.training_cost(data, m, skill))
            .ok_or(ActionError::UnknownCrew)?;
        if self.money < cost {
            return Err(ActionError::NotEnoughMoney { needed: cost });
        }
        self.money -= cost;
        if let Some(t) = self.trainings.iter_mut().find(|t| t.id == session) {
            t.enrolled.push(Enrollment {
                crew: crew_id,
                paid: cost,
            });
        }
        Ok(cost)
    }

    /// Désinscrit un équipier d'une session qui n'a pas commencé ; rembourse.
    pub fn unenroll(&mut self, session: u32, crew_id: u32) -> Result<f64, ActionError> {
        let clock = self.clock;
        let t = self
            .trainings
            .iter_mut()
            .find(|t| t.id == session)
            .ok_or(ActionError::UnknownTraining)?;
        if t.started(clock) {
            return Err(ActionError::TrainingStarted);
        }
        let index = t
            .enrolled
            .iter()
            .position(|e| e.crew == crew_id)
            .ok_or(ActionError::UnknownCrew)?;
        let refund = t.enrolled.remove(index).paid;
        self.money += refund;
        Ok(refund)
    }

    /// Annule une session qui n'a pas commencé ; rembourse les inscrits.
    pub fn cancel_training(&mut self, session: u32) -> Result<f64, ActionError> {
        let index = self
            .trainings
            .iter()
            .position(|t| t.id == session)
            .ok_or(ActionError::UnknownTraining)?;
        if self.trainings[index].started(self.clock) {
            return Err(ActionError::TrainingStarted);
        }
        let refund: f64 = self
            .trainings
            .remove(index)
            .enrolled
            .iter()
            .map(|e| e.paid)
            .sum();
        self.money += refund;
        Ok(refund)
    }

    /// Termine les sessions arrivées à échéance : chaque inscrit progresse, sauf
    /// malchance (`training_fail_chance`). Renvoie les sessions terminées avec,
    /// pour chaque inscrit, s'il a progressé.
    pub(crate) fn finish_trainings(
        &mut self,
        data: &GameData,
    ) -> Vec<(TrainingSession, Vec<(u32, bool)>)> {
        let clock = self.clock;
        let (done, pending): (Vec<_>, Vec<_>) = std::mem::take(&mut self.trainings)
            .into_iter()
            .partition(|t| clock >= t.end);
        self.trainings = pending;
        let rules = &data.crew;
        let engineer_cap = self.engineer_skill_cap(data);
        let mut results = Vec::new();
        for session in done {
            let mut outcome = Vec::new();
            for e in &session.enrolled {
                let mut seed = (session.id as u64).wrapping_mul(0xA24B_AED4_963E_E407)
                    ^ (e.crew as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ ((self.prestige.resets as u64) << 48);
                let passed = next(&mut seed) >= rules.training_fail_chance;
                if let Some(m) = self.crew.iter_mut().find(|m| m.id == e.crew) {
                    if passed {
                        let cap = match m.role {
                            CrewRole::Engineer => engineer_cap,
                            _ => 1.0,
                        };
                        let level = &mut m.skills[session.skill];
                        // Un plafond franchi d'avance (époque passée) n'est pas repris.
                        *level = (*level + rules.training_gain).min(cap.max(*level));
                    }
                    outcome.push((e.crew, passed));
                }
            }
            results.push((session, outcome));
        }
        if !results.is_empty() {
            self.sync_crew();
        }
        results
    }

    /// Tests : affecte à un train un conducteur sans compétence.
    #[cfg(test)]
    pub(crate) fn test_driver(&mut self, train: u32) -> u32 {
        self.next_crew_id += 1;
        self.crew.push(CrewMember {
            id: self.next_crew_id,
            name: "Conducteur d'essai".into(),
            role: CrewRole::Driver,
            skills: [0.0; 3],
            km: 0.0,
            train: Some(train),
            branch: None,
        });
        self.sync_crew();
        self.next_crew_id
    }

    pub fn crew_member(&self, id: u32) -> Option<&CrewMember> {
        self.crew.iter().find(|m| m.id == id)
    }

    /// Équipier d'un métier affecté à un train.
    pub fn crew_on(&self, train: u32, role: CrewRole) -> Option<&CrewMember> {
        self.crew
            .iter()
            .find(|m| m.train == Some(train) && m.role == role)
    }

    /// Embauche le candidat de rang `index` ; renvoie son identifiant.
    pub fn hire_crew(&mut self, data: &GameData, index: usize) -> Result<u32, ActionError> {
        self.hire_crew_for(data, index, None)
    }

    /// Premier train sans équipier de ce métier, `prefer` d'abord s'il en manque.
    pub fn understaffed_train(&self, role: CrewRole, prefer: Option<u32>) -> Option<u32> {
        if role == CrewRole::Engineer {
            return None;
        }
        let free = |id: u32| self.crew_on(id, role).is_none();
        prefer
            .filter(|id| self.train(*id).is_some() && free(*id))
            .or_else(|| self.trains.iter().map(|t| t.id).find(|id| free(*id)))
    }

    /// Premier train sans conducteur affecté, `prefer` d'abord s'il en manque.
    pub fn driverless_train(&self, prefer: Option<u32>) -> Option<u32> {
        self.understaffed_train(CrewRole::Driver, prefer)
    }

    /// Embauche le candidat de rang `index`. Un conducteur, comme un
    /// contrôleur, prend aussitôt un train qui n'en a pas (`prefer` d'abord) ;
    /// s'il n'y en a aucun, il attend en réserve. Renvoie son identifiant.
    pub fn hire_crew_for(
        &mut self,
        data: &GameData,
        index: usize,
        prefer: Option<u32>,
    ) -> Result<u32, ActionError> {
        let candidate = self.candidates.get(index).ok_or(ActionError::UnknownCrew)?;
        if candidate.role == CrewRole::Engineer
            && self.engineers().count() >= self.lab_seats(data) as usize
        {
            return Err(ActionError::LabFull);
        }
        let fee = self.hire_fee(data, candidate);
        if self.money < fee {
            return Err(ActionError::NotEnoughMoney { needed: fee });
        }
        self.money -= fee;
        let mut member = self.candidates.remove(index);
        match member.role {
            CrewRole::Driver => self.drivers_hired += 1,
            CrewRole::Engineer => self.engineers_hired += 1,
            CrewRole::Conductor => {}
        }
        self.next_crew_id += 1;
        member.id = self.next_crew_id;
        let role = member.role;
        self.crew.push(member);
        let id = self.next_crew_id;
        if let Some(train) = self.understaffed_train(role, prefer) {
            self.assign_crew(id, Some(train))?;
        }
        Ok(id)
    }

    /// Donne aux trains `trains` qui n'en ont pas un conducteur et un
    /// contrôleur de la réserve, les plus compétents d'abord (ceux en
    /// formation en dernier).
    pub(crate) fn staff_trains(&mut self, trains: &[u32]) {
        for role in [CrewRole::Driver, CrewRole::Conductor] {
            self.staff_trains_with(role, trains);
        }
    }

    /// Pourvoit les postes vides de tous les trains avec la réserve : appelé
    /// quand des équipiers se libèrent (train revendu, nouvelle sauvegarde).
    pub(crate) fn staff_all_trains(&mut self) {
        let ids: Vec<u32> = self.trains.iter().map(|t| t.id).collect();
        self.staff_trains(&ids);
    }

    /// Pourvoit le poste `role` des trains `trains` avec la réserve de ce métier.
    pub(crate) fn staff_trains_with(&mut self, role: CrewRole, trains: &[u32]) {
        if role == CrewRole::Engineer {
            return;
        }
        let mut reserve: Vec<(bool, f64, u32)> = self
            .crew
            .iter()
            .filter(|m| m.role == role && m.train.is_none())
            .map(|m| (self.in_training(m.id), -m.average(), m.id))
            .collect();
        reserve.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut reserve = reserve.into_iter().map(|(_, _, id)| id);
        for &train in trains {
            if self.crew_on(train, role).is_some() {
                continue;
            }
            let Some(member) = reserve.next() else { break };
            let _ = self.assign_crew(member, Some(train));
        }
    }

    /// Affecte un équipier à un train (ou le met en réserve avec `None`). Celui
    /// qui tenait ce poste sur ce train retourne en réserve.
    pub fn assign_crew(&mut self, crew_id: u32, train: Option<u32>) -> Result<(), ActionError> {
        let role = self
            .crew_member(crew_id)
            .ok_or(ActionError::UnknownCrew)?
            .role;
        if role == CrewRole::Engineer && train.is_some() {
            return Err(ActionError::EngineerOnTrain);
        }
        if let Some(train_id) = train {
            if self.train(train_id).is_none() {
                return Err(ActionError::UnknownTrain);
            }
            for other in self
                .crew
                .iter_mut()
                .filter(|m| m.train == Some(train_id) && m.role == role)
            {
                other.train = None;
            }
        }
        if let Some(member) = self.crew.iter_mut().find(|m| m.id == crew_id) {
            member.train = train;
        }
        self.sync_crew();
        Ok(())
    }

    /// Licencie un équipier.
    pub fn dismiss_crew(&mut self, crew_id: u32) -> Result<(), ActionError> {
        let index = self
            .crew
            .iter()
            .position(|m| m.id == crew_id)
            .ok_or(ActionError::UnknownCrew)?;
        self.crew.remove(index);
        // Une inscription à venir est remboursée ; une formation en cours est perdue.
        let clock = self.clock;
        let mut refund = 0.0;
        for t in &mut self.trainings {
            if !t.started(clock) {
                refund += t
                    .enrolled
                    .iter()
                    .filter(|e| e.crew == crew_id)
                    .map(|e| e.paid)
                    .sum::<f64>();
            }
            t.enrolled.retain(|e| e.crew != crew_id);
        }
        self.money += refund;
        self.sync_crew();
        Ok(())
    }

    /// Masse salariale des équipages, par heure de jeu.
    pub fn crew_wages_per_hour(&self, data: &GameData) -> f64 {
        self.crew.iter().map(|m| self.wage_of(data, m)).sum()
    }

    // ----- Bureau d'études -----

    /// Ingénieurs employés.
    pub fn engineers(&self) -> impl Iterator<Item = &CrewMember> {
        self.crew.iter().filter(|m| m.role == CrewRole::Engineer)
    }

    /// Ingénieurs au bureau en ce moment (ceux en formation sont absents).
    pub fn engineers_present(&self) -> impl Iterator<Item = &CrewMember> {
        self.engineers().filter(|m| !self.in_training(m.id))
    }

    /// Places au bureau d'études à l'époque actuelle.
    pub fn lab_seats(&self, data: &GameData) -> u32 {
        data.crew
            .engineers
            .seats
            .get(&self.era)
            .copied()
            .unwrap_or(1)
    }

    /// Apport d'un ingénieur à une recherche de la branche `branch`.
    pub fn engineer_contribution(data: &GameData, member: &CrewMember, branch: Branch) -> f64 {
        let r = &data.crew.engineers;
        let [method, _, versatility] = member.skills;
        let fit = if member.branch == Some(branch) {
            1.0
        } else {
            r.off_branch_min + (1.0 - r.off_branch_min) * versatility
        };
        r.max_contribution * (r.beginner_share + (1.0 - r.beginner_share) * method) * fit
    }

    /// Vitesse que le bureau donne à une recherche de cette branche (avant le
    /// bonus de prestige). Les apports sont rangés du plus fort au plus faible
    /// et comptent de moins en moins : embaucher en masse rapporte peu.
    pub fn lab_speed(&self, data: &GameData, branch: Branch) -> f64 {
        let r = &data.crew.engineers;
        let mut apports: Vec<f64> = self
            .engineers_present()
            .map(|m| Self::engineer_contribution(data, m, branch))
            .collect();
        if apports.is_empty() {
            return r.no_engineer_speed;
        }
        apports.sort_by(|a, b| b.total_cmp(a));
        let mut weight = 1.0;
        let mut total = 1.0;
        for a in apports {
            total += a * weight;
            weight *= r.team_decay;
        }
        total
    }

    /// Risque qu'une recherche parte sur une fausse piste, selon la rigueur
    /// moyenne des ingénieurs présents.
    pub fn setback_chance(&self, data: &GameData) -> f64 {
        let r = &data.crew.engineers;
        let rigor: Vec<f64> = self.engineers_present().map(|m| m.skills[1]).collect();
        let mean = if rigor.is_empty() {
            0.0
        } else {
            rigor.iter().sum::<f64>() / rigor.len() as f64
        };
        (r.setback_chance - r.setback_rigor_cut * mean).max(0.0)
    }

    /// Tirage (déterministe pour une partie donnée) : la recherche `id`
    /// part-elle sur une fausse piste ?
    pub(crate) fn roll_setback(&self, data: &GameData, id: &str) -> bool {
        let mut seed = id.bytes().fold(0xCBF2_9CE4_8422_2325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x0100_0000_01B3)
        }) ^ ((self.prestige.resets as u64) << 48)
            ^ (self.research_done.len() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        next(&mut seed) < self.setback_chance(data)
    }

    /// Une recherche terminée fait un peu progresser les ingénieurs présents,
    /// sans dépasser le plafond de l'époque.
    pub(crate) fn engineers_experience(&mut self, data: &GameData) {
        let cap = self.engineer_skill_cap(data);
        let gain = data.crew.engineers.xp_per_research;
        let present: Vec<u32> = self.engineers_present().map(|m| m.id).collect();
        for m in self.crew.iter_mut().filter(|m| present.contains(&m.id)) {
            for skill in &mut m.skills {
                *skill = (*skill + gain).min(cap.max(*skill));
            }
        }
    }

    /// Fait progresser l'équipage d'un train qui vient de parcourir `km`.
    pub(crate) fn train_crew_experience(&mut self, rules: &CrewRules, train: u32, km: f64) {
        for member in self.crew.iter_mut().filter(|m| m.train == Some(train)) {
            member.km += km;
            let gain = (rules.xp_per_km * km).min(1.0);
            for skill in &mut member.skills {
                // Progression de plus en plus lente à l'approche de la perfection.
                *skill = (*skill + (1.0 - *skill) * gain).min(1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{SimEvent, advance};

    const LINE: &str = "stockton_darlington";

    fn setup() -> (World, GameData) {
        let mut data = GameData::embedded().unwrap();
        data.events.clear();
        let mut world = World::new(&data);
        world.test_driver(1);
        advance(&mut world, &data, 10.0);
        (world, data)
    }

    fn member(world: &mut World, role: CrewRole, skills: [f64; 3]) -> u32 {
        world.next_crew_id += 1;
        let id = world.next_crew_id;
        world.crew.push(CrewMember {
            id,
            name: "Test".into(),
            role,
            skills,
            km: 0.0,
            train: None,
            branch: None,
        });
        id
    }

    #[test]
    fn candidates_are_the_same_for_a_given_batch_and_change_the_next() {
        let (world, data) = setup();
        let (other, _) = setup();
        assert_eq!(world.candidates.len(), 5);
        assert_eq!(world.candidates, other.candidates, "tirage déterministe");
        let drivers = world
            .candidates
            .iter()
            .filter(|c| c.role == CrewRole::Driver)
            .count();
        assert_eq!(drivers, 2);
        for c in &world.candidates[..4] {
            assert!(c.skills.iter().all(|s| (0.1..=1.0).contains(s)), "{c:?}");
            assert!(c.name.contains(' ') && c.train.is_none() && c.branch.is_none());
        }
        // Le dernier est un ingénieur, avec une spécialité, plafonné par l'époque.
        let engineer = &world.candidates[4];
        assert_eq!(engineer.role, CrewRole::Engineer);
        assert!(engineer.branch.is_some());
        assert!(engineer.skills.iter().all(|s| (0.05..=0.4).contains(s)));
        // Un arrivage toutes les 5 minutes réelles.
        let period = 5.0 * 60.0 * data.balance.time_scale;
        let mut later = world.clone();
        advance(&mut later, &data, period);
        assert_ne!(later.candidates, world.candidates);
        assert_eq!(later.candidates.len(), 5);
    }

    #[test]
    fn paying_brings_new_candidates_and_restarts_the_countdown() {
        let (mut world, data) = setup();
        let period = 5.0 * 60.0 * data.balance.time_scale;
        advance(&mut world, &data, period * 0.6);
        let before = world.candidates.clone();
        world.money = 1000.0;
        assert_eq!(world.candidates_reroll_cost(&data), 200.0);
        assert_eq!(world.reroll_candidates(&data), Ok(200.0));
        assert_eq!(world.money, 800.0);
        assert_eq!(world.candidates.len(), 5);
        assert_ne!(world.candidates, before);
        assert!((world.next_candidates_in(&data) - 5.0 * 60.0).abs() < 1e-6);
        // Les candidats restent jusqu'au prochain arrivage, compté depuis le paiement.
        let paid = world.candidates.clone();
        advance(&mut world, &data, period * 0.6);
        assert_eq!(world.candidates, paid);
        advance(&mut world, &data, period * 0.5);
        assert_ne!(world.candidates, paid);
    }

    #[test]
    fn hiring_costs_a_fee_and_better_people_cost_more() {
        let (mut world, data) = setup();
        world.drivers_hired = 1;
        // Conducteurs et contrôleurs seulement (les ingénieurs ont leur barème).
        let fees: Vec<f64> = world.candidates[..4]
            .iter()
            .map(|c| world.hire_fee(&data, c))
            .collect();
        let best = (0..4)
            .max_by(|a, b| {
                world.candidates[*a]
                    .average()
                    .total_cmp(&world.candidates[*b].average())
            })
            .unwrap();
        assert!(fees.iter().all(|f| *f <= fees[best]));
        assert!(matches!(
            world.hire_crew(&data, best),
            Err(ActionError::NotEnoughMoney { .. })
        ));
        world.money = 10_000.0;
        let name = world.candidates[best].name.clone();
        let id = world.hire_crew(&data, best).unwrap();
        assert!((world.money - (10_000.0 - fees[best])).abs() < 1e-9);
        assert_eq!(
            (world.candidates.len(), world.crew.len()),
            (4, 2),
            "fondateur + recrue"
        );
        assert_eq!(world.crew_member(id).unwrap().name, name);
        assert_eq!(world.hire_crew(&data, 9), Err(ActionError::UnknownCrew));
    }

    #[test]
    fn one_driver_and_one_conductor_per_train() {
        let (mut world, data) = setup();
        let a = member(&mut world, CrewRole::Driver, [0.5; 3]);
        let b = member(&mut world, CrewRole::Driver, [0.9; 3]);
        let c = member(&mut world, CrewRole::Conductor, [0.4; 3]);
        world.assign_crew(a, Some(1)).unwrap();
        world.assign_crew(c, Some(1)).unwrap();
        assert_eq!(
            world.trains[0].crew,
            TrainCrew {
                driver: [0.5; 3],
                conductor: [0.4; 3],
                has_driver: true,
            }
        );
        // Un second conducteur sur le même train renvoie le premier en réserve.
        world.assign_crew(b, Some(1)).unwrap();
        assert_eq!(world.crew_member(a).unwrap().train, None);
        assert_eq!(world.crew_on(1, CrewRole::Driver).unwrap().id, b);
        assert_eq!(world.trains[0].crew.driving(), 0.9);
        assert_eq!(
            world.assign_crew(a, Some(99)),
            Err(ActionError::UnknownTrain)
        );
        assert_eq!(
            world.assign_crew(99, Some(1)),
            Err(ActionError::UnknownCrew)
        );

        world.dismiss_crew(b).unwrap();
        assert_eq!(world.trains[0].crew.driver, [0.0; 3]);
        // Vendre le train remet son équipage en réserve.
        world.sell_train(&data, 1).unwrap();
        assert_eq!(world.crew_member(c).unwrap().train, None);
    }

    #[test]
    fn a_skilled_driver_is_faster_thriftier_and_gentler() {
        let run = |skills: Option<[f64; 3]>| {
            let (mut world, data) = setup();
            if let Some(skills) = skills {
                let id = member(&mut world, CrewRole::Driver, skills);
                world.assign_crew(id, Some(1)).unwrap();
            }
            world.dispatch(&data, 1).unwrap();
            let duration = world.trains[0].trip.unwrap().profile.duration_s();
            let money = world.money;
            advance(&mut world, &data, 4000.0);
            (
                duration,
                money - world.money,
                1.0 - world.lines[LINE].condition,
            )
        };
        let (plain, ace) = (run(None), run(Some([1.0; 3])));
        assert!(
            ace.0 < plain.0,
            "trajet plus court : {} contre {}",
            ace.0,
            plain.0
        );
        assert!(
            ace.2 < plain.2 * 0.75,
            "voie ménagée : {} contre {}",
            ace.2,
            plain.2
        );
        // Un conducteur qui ne sait que conduire n'économise ni charbon ni voie.
        let racer = run(Some([1.0, 0.0, 0.0]));
        assert!(
            (racer.2 / plain.2 - 1.0).abs() < 0.01,
            "même usure : {} contre {}",
            racer.2,
            plain.2
        );
        assert!(racer.0 == ace.0);
    }

    #[test]
    fn a_skilled_conductor_fills_trains_faster_and_collects_more() {
        let run = |skills: Option<[f64; 3]>| {
            let (mut world, mut data) = setup();
            data.balance.demand_per_1000_per_h = 0.0;
            if let Some(skills) = skills {
                let id = member(&mut world, CrewRole::Conductor, skills);
                world.assign_crew(id, Some(1)).unwrap();
            }
            world
                .stations
                .get_mut("stockton")
                .unwrap()
                .waiting
                .insert("tourist".into(), 100.0);
            advance(&mut world, &data, 5.0 * 60.0);
            let boarded = world.trains[0].count();
            advance(&mut world, &data, 10.0 * 60.0);
            world.dispatch(&data, 1).unwrap();
            let events = advance(&mut world, &data, 4000.0);
            let revenue = events
                .iter()
                .find_map(|e| match e {
                    SimEvent::Arrived { revenue, .. } => Some(*revenue),
                    _ => None,
                })
                .unwrap();
            (boarded, revenue, world.satisfaction_of("tourist"))
        };
        let (plain, ace) = (run(None), run(Some([1.0; 3])));
        assert_eq!((plain.0, ace.0), (20, 30), "embarquement 50 % plus rapide");
        assert!((ace.1 / plain.1 - 1.1).abs() < 1e-9, "recettes +10 %");
        assert!(ace.2 > plain.2, "les touristes apprécient l'accueil");
    }

    #[test]
    fn wages_are_paid_every_hour_and_follow_the_era() {
        let (mut world, data) = setup();
        world.crew.clear();
        let id = member(&mut world, CrewRole::Driver, [0.5; 3]);
        // 3 de base + 9 × 0,5 de compétence.
        assert_eq!(world.wage_of(&data, world.crew_member(id).unwrap()), 7.5);
        let before = world.money;
        advance(&mut world, &data, 10.0 * 3600.0);
        assert!(
            (before - world.money - 75.0).abs() < 1e-6,
            "payé même en réserve"
        );
        world.era = "steam".into();
        let wage = world.wage_of(&data, world.crew_member(id).unwrap());
        assert!((wage - 7.5 * 3.0 * 1.3).abs() < 1e-9, "{wage}");
    }

    #[test]
    fn crew_improves_with_the_kilometres() {
        let (mut world, data) = setup();
        world.research_done.insert("hand_signals".into());
        let driver = member(&mut world, CrewRole::Driver, [0.2, 0.5, 1.0]);
        let reserve = member(&mut world, CrewRole::Driver, [0.2; 3]);
        world.assign_crew(driver, Some(1)).unwrap();
        world.money = 1e6;
        advance(&mut world, &data, 6.0 * 86_400.0);
        let m = world.crew_member(driver).unwrap();
        assert!(m.km > 800.0, "{}", m.km);
        assert!(
            m.skills[0] > 0.21 && m.skills[1] > 0.5 && m.skills[2] == 1.0,
            "{:?}",
            m.skills
        );
        assert!(m.skills[0] < 1.0);
        // Le train reprend les compétences de son équipage au pas de simulation suivant.
        let gap = (world.trains[0].crew.driving() - m.skills[0]).abs();
        assert!(gap < 1e-4, "le train suit les progrès : écart {gap}");
        assert_eq!(
            world.crew_member(reserve).unwrap().skills,
            [0.2; 3],
            "la réserve n'apprend rien"
        );
    }

    #[test]
    fn a_new_game_has_no_driver_and_the_first_one_is_hired_without_fee() {
        let data = GameData::embedded().unwrap();
        let mut world = World::new(&data);
        advance(&mut world, &data, 10.0);
        assert!(world.crew.is_empty() && !world.trains[0].crew.has_driver);
        assert_eq!(world.dispatch(&data, 1), Err(ActionError::NoDriver));
        // Recruté, il prend d'office le train qui n'avait personne.
        let index = world
            .candidates
            .iter()
            .position(|c| c.role == CrewRole::Driver)
            .unwrap();
        assert_eq!(world.hire_fee(&data, &world.candidates[index]), 0.0);
        let id = world.hire_crew(&data, index).unwrap();
        assert_eq!(world.money, data.balance.start_money, "prime offerte");
        assert_eq!(world.crew_member(id).unwrap().train, Some(1));
        assert!(world.dispatch(&data, 1).is_ok());
        // Le conducteur suivant se paie.
        let next = world
            .candidates
            .iter()
            .find(|c| c.role == CrewRole::Driver)
            .unwrap();
        assert!(world.hire_fee(&data, next) > 0.0);
    }

    #[test]
    fn conductors_take_a_train_on_their_own_like_drivers() {
        let (mut world, data) = setup();
        world.money = 1e6;
        // Le train d'essai a un conducteur, mais pas de contrôleur.
        assert!(world.crew_on(1, CrewRole::Conductor).is_none());
        let index = world
            .candidates
            .iter()
            .position(|c| c.role == CrewRole::Conductor)
            .unwrap();
        let first = world.hire_crew(&data, index).unwrap();
        assert_eq!(world.crew_member(first).unwrap().train, Some(1));
        assert_ne!(world.trains[0].crew.conductor, [0.0; 3]);

        // Le train est pourvu : le contrôleur suivant attend en réserve…
        let index = world
            .candidates
            .iter()
            .position(|c| c.role == CrewRole::Conductor)
            .unwrap();
        let second = world.hire_crew(&data, index).unwrap();
        assert_eq!(world.crew_member(second).unwrap().train, None);

        // … jusqu'à ce qu'une machine arrive : elle part avec un équipage complet.
        world.research_done.insert("multitubular_boiler".into());
        world.era = "steam".into();
        let driver = member(&mut world, CrewRole::Driver, [0.4; 3]);
        let new_train = world.buy_locomotive(&data, "rocket", LINE).unwrap();
        assert_eq!(world.crew_member(second).unwrap().train, Some(new_train));
        assert_eq!(world.crew_member(driver).unwrap().train, Some(new_train));

        // Train revendu : son équipage reprend le poste vide d'un autre train.
        world.assign_crew(first, None).unwrap();
        world.sell_train(&data, new_train).unwrap();
        assert_eq!(world.crew_member(second).unwrap().train, Some(1));
    }

    #[test]
    fn a_train_never_has_two_drivers() {
        let (mut world, data) = setup();
        let first = world.crew_on(1, CrewRole::Driver).unwrap().id;
        let second = member(&mut world, CrewRole::Driver, [0.5; 3]);
        world.assign_crew(second, Some(1)).unwrap();
        assert_eq!(
            world.crew_member(first).unwrap().train,
            None,
            "le titulaire cède sa place"
        );
        // Une sauvegarde avec deux conducteurs sur un train n'en garde qu'un.
        world.crew.iter_mut().for_each(|m| m.train = Some(1));
        world.reconcile(&data);
        let drivers = world
            .crew
            .iter()
            .filter(|m| m.train == Some(1) && m.role == CrewRole::Driver)
            .count();
        assert_eq!(drivers, 1);
        // Une recrue ne prend jamais un train déjà pourvu.
        world.money = 1e6;
        world.drivers_hired = 1;
        let index = world
            .candidates
            .iter()
            .position(|c| c.role == CrewRole::Driver)
            .unwrap();
        let id = world.hire_crew(&data, index).unwrap();
        assert_eq!(world.crew_member(id).unwrap().train, None);
    }

    #[test]
    fn training_sessions_take_five_people_and_cost_by_level() {
        let (mut world, data) = setup();
        world.money = 1e6;
        let session = world.schedule_training(&data, CrewRole::Driver, 1).unwrap();
        let t = world.training(session).unwrap();
        assert_eq!(t.start, world.clock + 6.0 * 3600.0);
        assert_eq!(t.end, t.start + 8.0 * 3600.0);

        let ids: Vec<u32> = (0..6)
            .map(|i| member(&mut world, CrewRole::Driver, [0.0, i as f64 * 0.1, 0.0]))
            .collect();
        let half = member(&mut world, CrewRole::Driver, [0.0, 0.5, 0.0]);
        let perfect = member(&mut world, CrewRole::Driver, [0.0, 1.0, 0.0]);
        let guard = member(&mut world, CrewRole::Conductor, [0.0; 3]);
        assert_eq!(
            world.training_cost(&data, world.crew_member(half).unwrap(), 1),
            Some(60.0 * (1.0 + 6.0 * 0.25))
        );
        assert_eq!(
            world.enroll(&data, session, guard),
            Err(ActionError::WrongRole)
        );
        assert_eq!(
            world.enroll(&data, session, perfect),
            Err(ActionError::MaxLevel)
        );
        let money = world.money;
        for id in &ids[..5] {
            world.enroll(&data, session, *id).unwrap();
        }
        assert!(world.money < money);
        assert_eq!(
            world.enroll(&data, session, ids[5]),
            Err(ActionError::TrainingFull)
        );
        // Un équipier ne suit qu'une formation à la fois.
        let other = world.schedule_training(&data, CrewRole::Driver, 0).unwrap();
        assert_eq!(
            world.enroll(&data, other, ids[0]),
            Err(ActionError::AlreadyEnrolled)
        );
        // Se désinscrire libère la place et rembourse.
        let before = world.money;
        let refund = world.unenroll(session, ids[4]).unwrap();
        assert_eq!(world.money, before + refund);
        world.enroll(&data, session, ids[5]).unwrap();
        // Annuler une session rembourse tout le monde.
        world.enroll(&data, other, ids[4]).unwrap();
        let before = world.money;
        assert!(world.cancel_training(other).unwrap() > 0.0);
        assert!(world.money > before && world.training(other).is_none());

        // Une fois commencée, plus d'inscription ni d'annulation.
        advance(&mut world, &data, 6.0 * 3600.0 + 10.0);
        assert_eq!(
            world.enroll(&data, session, ids[4]),
            Err(ActionError::TrainingStarted)
        );
        assert_eq!(
            world.cancel_training(session),
            Err(ActionError::TrainingStarted)
        );
        assert!(world.in_training(ids[0]));
    }

    #[test]
    fn about_one_trainee_in_ten_learns_nothing() {
        let (mut world, data) = setup();
        world.money = 1e9;
        let (mut passed, mut failed) = (0, 0);
        for _ in 0..30 {
            let session = world
                .schedule_training(&data, CrewRole::Conductor, 2)
                .unwrap();
            let ids: Vec<u32> = (0..5)
                .map(|_| member(&mut world, CrewRole::Conductor, [0.0, 0.0, 0.3]))
                .collect();
            for id in &ids {
                world.enroll(&data, session, *id).unwrap();
            }
            let events = advance(&mut world, &data, 14.0 * 3600.0 + 10.0);
            let done = events
                .iter()
                .find_map(|e| match e {
                    SimEvent::TrainingDone { passed, failed, .. } => {
                        Some((passed.clone(), failed.clone()))
                    }
                    _ => None,
                })
                .expect("la session se termine");
            assert_eq!(done.0.len() + done.1.len(), 5);
            for id in &done.0 {
                assert!((world.crew_member(*id).unwrap().skills[2] - 0.4).abs() < 1e-9);
            }
            for id in &done.1 {
                assert_eq!(world.crew_member(*id).unwrap().skills[2], 0.3);
            }
            passed += done.0.len();
            failed += done.1.len();
            assert!(world.trainings.is_empty());
        }
        let rate = failed as f64 / (passed + failed) as f64;
        assert!((0.04..0.18).contains(&rate), "taux d'échec {rate}");
    }

    #[test]
    fn a_driver_in_training_leaves_his_train_at_the_station() {
        let (mut world, data) = setup();
        world.money = 1e6;
        let driver = world.crew_on(1, CrewRole::Driver).unwrap().id;
        let session = world.schedule_training(&data, CrewRole::Driver, 0).unwrap();
        world.enroll(&data, session, driver).unwrap();
        assert!(
            world.dispatch(&data, 1).is_ok(),
            "pas encore parti en formation"
        );
        advance(&mut world, &data, 4000.0);
        advance(&mut world, &data, 6.0 * 3600.0);
        assert!(world.in_training(driver));
        assert!(!world.trains[0].crew.has_driver);
        assert_eq!(world.dispatch(&data, 1), Err(ActionError::NoDriver));
        // À son retour, il reprend son train.
        advance(&mut world, &data, 8.0 * 3600.0);
        assert!(!world.in_training(driver));
        assert!(world.trains[0].crew.has_driver);
        assert_eq!(world.crew_member(driver).unwrap().train, Some(1));
    }

    fn engineer(world: &mut World, branch: Branch, skills: [f64; 3]) -> u32 {
        let id = member(world, CrewRole::Engineer, skills);
        world.crew.iter_mut().find(|m| m.id == id).unwrap().branch = Some(branch);
        id
    }

    #[test]
    fn the_lab_runs_at_half_speed_without_engineers_and_tops_out_below_x2_5() {
        let (mut world, data) = setup();
        let traction = Branch::Traction;
        assert_eq!(world.lab_speed(&data, traction), 0.5);
        // Un débutant : 1 + 0,45 × 0,2.
        engineer(&mut world, traction, [0.0; 3]);
        assert!((world.lab_speed(&data, traction) - 1.09).abs() < 1e-9);
        world.crew.retain(|m| m.role != CrewRole::Engineer);
        // Cinq experts dans la bonne branche : rendements décroissants.
        for _ in 0..5 {
            engineer(&mut world, traction, [1.0; 3]);
        }
        let aces = world.lab_speed(&data, traction);
        assert!((2.3..2.5).contains(&aces), "{aces}");
        // Hors spécialité, sans polyvalence : bien moins.
        world.crew.retain(|m| m.role != CrewRole::Engineer);
        for _ in 0..5 {
            engineer(&mut world, Branch::Comfort, [1.0, 1.0, 0.0]);
        }
        let off = world.lab_speed(&data, traction);
        assert!(off < 1.6 && off > 1.4, "{off}");
        assert_eq!(world.lab_speed(&data, Branch::Comfort), aces);
    }

    #[test]
    fn hiring_engineers_first_is_free_then_the_lab_fills_up() {
        let (mut world, data) = setup();
        world.money = 1e9;
        let first = world
            .candidates
            .iter()
            .position(|c| c.role == CrewRole::Engineer)
            .unwrap();
        assert_eq!(world.hire_fee(&data, &world.candidates[first]), 0.0);
        let id = world.hire_crew(&data, first).unwrap();
        assert_eq!(
            world.assign_crew(id, Some(1)),
            Err(ActionError::EngineerOnTrain)
        );
        engineer(&mut world, Branch::Braking, [0.1; 3]);
        // Deux places chez les pionniers.
        let period = 5.0 * 60.0 * data.balance.time_scale;
        advance(&mut world, &data, period);
        let next = world
            .candidates
            .iter()
            .position(|c| c.role == CrewRole::Engineer)
            .unwrap();
        assert!(world.hire_fee(&data, &world.candidates[next]) > 0.0);
        assert_eq!(world.hire_crew(&data, next), Err(ActionError::LabFull));
        world.era = "steam".into();
        assert!(world.hire_crew(&data, next).is_ok());
    }

    #[test]
    fn engineer_training_is_dearer_longer_and_capped_by_the_era() {
        let (mut world, data) = setup();
        world.money = 1e9;
        let low = engineer(&mut world, Branch::Signalling, [0.35, 0.0, 0.0]);
        let capped = engineer(&mut world, Branch::Signalling, [0.4, 0.0, 0.0]);
        let driver = member(&mut world, CrewRole::Driver, [0.35; 3]);
        let cost = |w: &World, id| w.training_cost(&data, w.crew_member(id).unwrap(), 0);
        assert!((cost(&world, low).unwrap() / cost(&world, driver).unwrap() - 3.0).abs() < 1e-9);
        assert_eq!(cost(&world, capped), None, "plafond des pionniers : 0,4");
        let session = world
            .schedule_training(&data, CrewRole::Engineer, 0)
            .unwrap();
        let t = world.training(session).unwrap();
        assert_eq!(t.end - t.start, 12.0 * 3600.0);
        world.enroll(&data, session, low).unwrap();
        // En formation, il quitte le bureau.
        advance(&mut world, &data, 6.0 * 3600.0 + 10.0);
        assert_eq!(world.engineers_present().count(), 1);
        advance(&mut world, &data, 12.0 * 3600.0);
        let level = world.crew_member(low).unwrap().skills[0];
        assert!(
            level == 0.35 || (level - 0.4).abs() < 1e-9,
            "gain rogné : {level}"
        );
    }

    #[test]
    fn rigor_cuts_setbacks_and_finished_research_teaches_a_little() {
        let (mut world, data) = setup();
        assert!((world.setback_chance(&data) - 0.15).abs() < 1e-9);
        let id = engineer(&mut world, Branch::Signalling, [0.2, 1.0, 0.2]);
        assert!((world.setback_chance(&data) - 0.03).abs() < 1e-9);
        // Sur beaucoup de tirages, le taux suit la probabilité.
        world.crew.retain(|m| m.id != id);
        let hits = (0..2000)
            .filter(|i| {
                world.research_done.insert(format!("x{i}"));
                world.roll_setback(&data, "hand_signals")
            })
            .count();
        let rate = hits as f64 / 2000.0;
        assert!((0.11..0.19).contains(&rate), "{rate}");

        let (mut world, data) = setup();
        let id = engineer(&mut world, Branch::Signalling, [0.2, 0.2, 0.2]);
        world.money = 1e6;
        world.start_research(&data, "hand_signals").unwrap();
        advance(&mut world, &data, 24.0 * 3600.0);
        assert!(world.research_done.contains("hand_signals"));
        let skills = world.crew_member(id).unwrap().skills;
        assert!(skills.iter().all(|s| (s - 0.21).abs() < 1e-9), "{skills:?}");
    }
}
