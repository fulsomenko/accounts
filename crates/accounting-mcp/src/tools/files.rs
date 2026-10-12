use crate::error::{to_mcp_error, McpToolError};
use crate::helpers::{invalid, ok_json, parse_amount, parse_fiscal_year_id, require_absolute};
use crate::responses::{RenderedDocumentResponse, WrittenFile, WrittenFilesResponse};
use crate::AccountingMcpServer;
use accounting_domain::k2::{render_markdown, K2Input};
use accounting_domain::sru::{Ink2sAdjustments, Ink2sAnswers};
use accounting_domain::Amount;
use accounting_service::{AccountingOperations, Ink2Request};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData as McpError},
    schemars, tool, tool_router,
};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Tool input for `export_sie4`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ExportSie4Request {
    #[schemars(description = "Fiscal year UUID (from list_fiscal_years)")]
    pub fiscal_year_id: String,
    #[schemars(description = "Absolute path of the SIE file to write on the server's machine")]
    pub output_path: String,
}

/// Tool input for `import_sie4`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ImportSie4Request {
    #[schemars(description = "Absolute path of the SIE 4 file to read on the server's machine")]
    pub input_path: String,
}

/// Tool input for `export_ink2_sru`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ExportInk2Request {
    #[schemars(description = "Closed fiscal year UUID")]
    pub fiscal_year_id: String,
    #[schemars(
        description = "Absolute directory for INFO.SRU and BLANKETTER.SRU; created if missing"
    )]
    pub output_dir: String,
    #[schemars(description = "Sender postal code")]
    pub postnr: String,
    #[schemars(description = "Sender city")]
    pub postort: String,
    #[schemars(description = "Sender street address, optional")]
    pub adress: Option<String>,
    #[schemars(
        description = "INK2S question: an uppdragstagare (accountant) has the right to submit"
    )]
    pub uppdragstagare_bitratt: bool,
    #[schemars(description = "INK2S question: the annual report has been audited (reviderad)")]
    pub reviderad: bool,
    #[schemars(
        description = "INK2S manual adjustments: field code (e.g. \"7653\") to whole kronor"
    )]
    pub adjustments: Option<BTreeMap<String, i64>>,
}

/// Tool input for `render_k2`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RenderK2Request {
    #[schemars(description = "Closed fiscal year UUID")]
    pub fiscal_year_id: String,
    #[schemars(description = "Absolute path of the Markdown file to write")]
    pub output_path: String,
    #[schemars(description = "Text for the section Allmänt om verksamheten")]
    pub allmant_om_verksamheten: String,
    #[schemars(description = "Text for Väsentliga händelser under räkenskapsåret")]
    pub vasentliga_handelser: String,
    #[schemars(description = "Average number of employees this year")]
    pub medelantal_anstallda: u32,
    #[schemars(description = "Average number of employees the previous year, optional")]
    pub medelantal_anstallda_foregaende: Option<u32>,
    #[schemars(description = "Proposed dividend as a decimal string; absent means 0.00")]
    pub utdelning: Option<String>,
    #[schemars(description = "Board members, one entry per person")]
    pub styrelse: Vec<String>,
}

fn io_error(path: &Path, source: std::io::Error) -> McpError {
    McpToolError::Io {
        path: path.display().to_string(),
        source,
    }
    .into()
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<WrittenFile, McpError> {
    std::fs::write(path, bytes).map_err(|e| io_error(path, e))?;
    Ok(WrittenFile {
        path: path.display().to_string(),
        bytes: bytes.len() as u64,
    })
}

fn ink2_request(req: &ExportInk2Request) -> Result<Ink2Request, McpError> {
    let mut adjustments = BTreeMap::new();
    for (code, value) in req.adjustments.iter().flatten() {
        let field: u16 = code
            .parse()
            .map_err(|_| invalid("adjustments", format!("'{code}' is not a field code")))?;
        adjustments.insert(field, *value);
    }
    Ok(Ink2Request {
        sender_postnr: req.postnr.clone(),
        sender_postort: req.postort.clone(),
        sender_adress: req.adress.clone(),
        answers: Ink2sAnswers {
            uppdragstagare_bitratt: req.uppdragstagare_bitratt,
            reviderad: req.reviderad,
        },
        adjustments: Ink2sAdjustments(adjustments),
    })
}

fn k2_input(req: &RenderK2Request) -> Result<K2Input, McpError> {
    let utdelning = match req.utdelning.as_deref() {
        Some(s) => parse_amount("utdelning", s)?,
        None => Amount::ZERO,
    };
    Ok(K2Input {
        allmant_om_verksamheten: req.allmant_om_verksamheten.trim_end().to_string(),
        vasentliga_handelser: req.vasentliga_handelser.trim_end().to_string(),
        medelantal_anstallda: req.medelantal_anstallda,
        medelantal_anstallda_foregaende: req.medelantal_anstallda_foregaende,
        utdelning,
        styrelse: req.styrelse.clone(),
    })
}

#[tool_router(router = files_router, vis = "pub(crate)")]
impl AccountingMcpServer {
    #[tool(
        description = "Export one fiscal year as a SIE 4 file at an absolute path; returns the path and size, not the bytes"
    )]
    pub async fn export_sie4(
        &self,
        Parameters(req): Parameters<ExportSie4Request>,
    ) -> Result<CallToolResult, McpError> {
        let year = parse_fiscal_year_id("fiscal_year_id", &req.fiscal_year_id)?;
        let path = require_absolute("output_path", &req.output_path)?;
        let bytes = self.ctx.export_sie4(year).await.map_err(to_mcp_error)?;
        ok_json(&WrittenFilesResponse {
            files: vec![write_file(&path, &bytes)?],
        })
    }

    #[tool(
        description = "Import a SIE 4 file from an absolute path. Numbered vouchers keep their series and number, unnumbered ones become drafts"
    )]
    pub async fn import_sie4(
        &self,
        Parameters(req): Parameters<ImportSie4Request>,
    ) -> Result<CallToolResult, McpError> {
        let path = require_absolute("input_path", &req.input_path)?;
        let bytes = std::fs::read(&path).map_err(|e| io_error(&path, e))?;
        let (summary, _) = self.ctx.import_sie4(&bytes).await.map_err(to_mcp_error)?;
        ok_json(&summary)
    }

    #[tool(
        description = "Write INFO.SRU and BLANKETTER.SRU (INK2, INK2R, INK2S) for a closed fiscal year into an absolute directory"
    )]
    pub async fn export_ink2_sru(
        &self,
        Parameters(req): Parameters<ExportInk2Request>,
    ) -> Result<CallToolResult, McpError> {
        let year = parse_fiscal_year_id("fiscal_year_id", &req.fiscal_year_id)?;
        let dir = require_absolute("output_dir", &req.output_dir)?;
        let request = ink2_request(&req)?;
        let sru = self
            .ctx
            .export_ink2(year, request)
            .await
            .map_err(to_mcp_error)?;
        std::fs::create_dir_all(&dir).map_err(|e| io_error(&dir, e))?;
        ok_json(&WrittenFilesResponse {
            files: vec![
                write_file(&dir.join("INFO.SRU"), &sru.info)?,
                write_file(&dir.join("BLANKETTER.SRU"), &sru.blanketter)?,
            ],
        })
    }

    #[tool(
        description = "Render the K2 årsredovisning of a closed fiscal year as Markdown, written to an absolute path and returned"
    )]
    pub async fn render_k2(
        &self,
        Parameters(req): Parameters<RenderK2Request>,
    ) -> Result<CallToolResult, McpError> {
        let year = parse_fiscal_year_id("fiscal_year_id", &req.fiscal_year_id)?;
        let path = require_absolute("output_path", &req.output_path)?;
        let doc = self.ctx.k2_document(year, k2_input(&req)?).await;
        let markdown = render_markdown(&doc.map_err(to_mcp_error)?);
        let file = write_file(&path, markdown.as_bytes())?;
        ok_json(&RenderedDocumentResponse {
            path: file.path,
            bytes: file.bytes,
            markdown,
        })
    }
}
