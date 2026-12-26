use std::sync::Arc;

use crate::db::Database;
use crate::errors::AppError;
use crate::execution::PlanRuntimeManager;
use crate::managed::{PlanRegistry, SessionInfo, Storage};
use crate::orchestrators::QuestOrchestrator;
use crate::repositories::{QuestRepository, QuestStateRepository, SessionRepository};
use crate::services::{QuestService, QuestStateService};

pub struct AppState {
    pub database: Arc<Database>,
    pub storage: Arc<Storage>,

    pub session_info: Arc<SessionInfo>,
    pub session_repo: Arc<SessionRepository>,

    pub plan_registry: Arc<PlanRegistry>,
    pub plan_manager: Arc<PlanRuntimeManager>,

    pub quest_repo: Arc<QuestRepository>,
    pub quest_service: Arc<QuestService>,
    pub quest_state_repo: Arc<QuestStateRepository>,
    pub quest_state_service: Arc<QuestStateService>,
    pub quest_orchestrator: Arc<QuestOrchestrator>,
}

impl AppState {
    pub fn new(storage: Arc<Storage>, database: Arc<Database>) -> Result<Self, AppError> {
        // Managed
        let session_info = {
            let session_repo = Arc::new(SessionRepository::new());
            let mut conn = database.conn()?;
            Arc::new(SessionInfo::new(&session_repo, &mut conn)?)
        };
        let plan_registry = Arc::new(PlanRegistry::new());
        let plan_manager = Arc::new(PlanRuntimeManager::new());

        // Repositories
        let session_repo = Arc::new(SessionRepository::new());
        let quest_repo = Arc::new(QuestRepository::new());
        let quest_state_repo = Arc::new(QuestStateRepository::new());

        // Services
        let quest_service = Arc::new(QuestService::new(Arc::clone(&quest_repo)));
        let quest_state_service = Arc::new(QuestStateService::new(Arc::clone(&quest_state_repo)));

        // Orchestrators
        let quest_orchestrator = Arc::new(QuestOrchestrator::new(
            Arc::clone(&quest_service),
            Arc::clone(&quest_state_service),
            Arc::clone(&plan_manager),
        ));

        Ok(Self {
            database,
            storage,
            session_info,
            plan_registry,
            plan_manager,
            session_repo,
            quest_repo,
            quest_state_repo,
            quest_service,
            quest_state_service,
            quest_orchestrator,
        })
    }
}