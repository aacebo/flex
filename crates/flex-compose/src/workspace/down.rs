use flex_core::Context;

use crate::Workspace;

impl Workspace {
    pub async fn down(
        &self,
        _context: &Context,
        _tenant_id: uuid::Uuid,
        _account_id: uuid::Uuid,
    ) -> Result<(), Box<dyn std::error::Error>> {
        todo!()
    }
}
