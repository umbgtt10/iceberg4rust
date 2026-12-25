// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

use crate::traits::render_failure::RenderFailure;
use crate::traits::risk_report::RiskReport;

pub trait ReportRenderer {
    fn render(&self, report: &RiskReport<'_>) -> Result<String, RenderFailure>;
}
