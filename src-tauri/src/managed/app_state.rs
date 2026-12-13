use std::sync::Arc;

use crate::db::Database;
use crate::errors::AppError;
use crate::execution::PlanManager;
use crate::managed::{PlanRegistry, PlansStats, SessionInfo, Storage};
use crate::orchestrators::QuestOrchestrator;
use crate::repositories::{QuestRepository, SessionRepository};
use crate::services::QuestService;

pub struct AppState {
    pub database: Arc<Database>,
    pub storage: Arc<Storage>,

    pub session_info: Arc<SessionInfo>,
    pub session_repo: Arc<SessionRepository>,

    pub plan_registry: Arc<PlanRegistry>,
    pub plan_stats: Arc<PlansStats>,
    pub plan_manager: Arc<PlanManager>,

    pub quest_repo: Arc<QuestRepository>,
    pub quest_service: Arc<QuestService>,
    pub quest_orchestrator: Arc<QuestOrchestrator>,
}

impl AppState {
    pub fn new(storage: Arc<Storage>, database: Arc<Database>) -> Result<Self, AppError> {
        let session_repo = Arc::new(SessionRepository::new());
        let session_info = {
            let mut conn = database.conn()?;
            Arc::new(SessionInfo::new(&session_repo, &mut conn)?)
        };

        let plan_registry = Arc::new(PlanRegistry::new());
        let plan_stats = Arc::new(PlansStats::new(session_info.id));
        let plan_manager = Arc::new(PlanManager::new(Arc::clone(&plan_stats)));

        let quest_repo = Arc::new(QuestRepository::new());
        let quest_service = Arc::new(QuestService::new(Arc::clone(&quest_repo)));
        let quest_orchestrator =
            Arc::new(QuestOrchestrator::new(Arc::clone(&quest_service)));

        Ok(Self {
            database,
            storage,
            session_info,
            session_repo,
            plan_registry,
            plan_stats,
            plan_manager,
            quest_repo,
            quest_service,
            quest_orchestrator,
        })
    }
}