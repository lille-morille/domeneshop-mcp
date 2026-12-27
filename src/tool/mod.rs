pub mod create_dns_record;
pub mod delete_dns_record;
mod dns;
pub mod get_domain;
pub mod list_dns_records;
pub mod list_domains;
pub mod update_dns_record;

use rmcp::{
    ErrorData as McpError, RoleServer,
    handler::server::wrapper::Parameters,
    service::RequestContext,
    tool, tool_router,
};

use crate::{auth, server::DomeneshopServer};

#[tool_router(vis = "pub")]
impl DomeneshopServer {
    #[tool(
        description = "List the names of all domains on the authenticated Domeneshop account as a \
            JSON array. Use this for discovery, then call `get_domain` for details on a domain or \
            `list_dns_records` for its DNS records."
    )]
    pub async fn list_domains(
        &self,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, McpError> {
        let client = auth::api_client_for(&ctx)?;
        list_domains::handle(&client).await
    }

    #[tool(
        description = "Fetch the registration details of a single domain by name: id, status, \
            dates and nameservers. For its DNS records, use `list_dns_records`."
    )]
    pub async fn get_domain(
        &self,
        Parameters(params): Parameters<get_domain::Params>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, McpError> {
        let client = auth::api_client_for(&ctx)?;
        get_domain::handle(&client, params).await
    }

    #[tool(
        description = "List the DNS records of a domain, optionally for one host only. Each \
            record has the `id` that `update_dns_record` and `delete_dns_record` need. Call \
            this before you change or delete a record."
    )]
    pub async fn list_dns_records(
        &self,
        Parameters(params): Parameters<list_dns_records::Params>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, McpError> {
        let client = auth::api_client_for(&ctx)?;
        list_dns_records::handle(&client, params).await
    }

    #[tool(
        description = "Create a new DNS record on a Domeneshop-managed domain. \
            Supports A, AAAA, CNAME, MX, SRV, TLSA, and TXT."
    )]
    pub async fn create_dns_record(
        &self,
        Parameters(params): Parameters<create_dns_record::Params>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, McpError> {
        let client = auth::api_client_for(&ctx)?;
        create_dns_record::handle(&client, params).await
    }

    #[tool(
        description = "Replace an existing DNS record. All fields of the record are overwritten, \
            so you must supply the full record, not a diff."
    )]
    pub async fn update_dns_record(
        &self,
        Parameters(params): Parameters<update_dns_record::Params>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, McpError> {
        let client = auth::api_client_for(&ctx)?;
        update_dns_record::handle(&client, params).await
    }

    #[tool(description = "Delete a DNS record by its id, as given by `list_dns_records`.")]
    pub async fn delete_dns_record(
        &self,
        Parameters(params): Parameters<delete_dns_record::Params>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, McpError> {
        let client = auth::api_client_for(&ctx)?;
        delete_dns_record::handle(&client, params).await
    }
}
