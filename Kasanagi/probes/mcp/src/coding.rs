// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kasanagi::capability::{adopt_agent_result, list_agent_task_results};
use kasanagi::project_store::PendingEnrollment;

use super::*;

const SKU_TASK: &str = "Normalize stock codes by removing spaces at both ends and converting to lowercase. Run the stock-code regression tests and return the exact Git patch and test outcome.";
const TOTALS_TASK: &str = "Calculate the order line total in integer cents from unit cost and quantity. Run the order-total regression tests and return the exact Git patch and test outcome.";

pub(super) fn verify(endpoint: &Path) -> Result<()> {
    let trust = LocalProjectTrust::open_default()?;
    let directory = tempfile::tempdir()?;
    let passphrase = SecretString::from("Synthetic first coding device passphrase");
    let mut owner =
        ProjectStore::create_with_trust(&directory.path().join("owner.db"), &passphrase, &trust)?;
    let member = enroll(&mut owner, directory.path(), &trust)?;
    require(
        owner.project() == member.project() && owner.device() != member.device(),
        "enrollment did not create an independent signed device in the same Project",
    )?;
    let sku = ReviewedTask::prepare(owner, "Stock codes", SKU_TASK)?;
    let totals = ReviewedTask::prepare(member, "Order totals", TOTALS_TASK)?;
    require(
        sku.oid == totals.oid,
        "devices approved different revisions of the synthetic checkout",
    )?;
    std::fs::create_dir("/work/reviewed")?;
    for (case, sequence, reviewed, excluded) in [
        ("sku", 1, &sku, totals.source),
        ("totals", 2, &totals, sku.source),
    ] {
        let work = Work {
            case,
            task: TaskId(sequence),
            holder: AgentId(sequence * 100 + 3),
            source: reviewed.source,
            excluded: [reviewed.private, excluded],
            baseline: reviewed.baseline,
            oid: &reviewed.oid,
            stock_codex: sequence == 1 && codex::available(),
        };
        work.run(endpoint, directory.path(), &reviewed.store)?;
    }
    sku.refuses_other_result(TaskId(2))?;
    totals.refuses_other_result(TaskId(1))?;
    println!("Two enrolled devices approved the same Git revision and retained separate results");
    Ok(())
}

fn enroll(
    owner: &mut ProjectStore,
    directory: &Path,
    trust: &LocalProjectTrust,
) -> Result<ProjectStore> {
    let now = PublicationTime(fixture_time()?);
    let deadline = PublicationTime(now.0.checked_add(60).ok_or("clock")?);
    let offer = owner.issue_invitation(now, deadline)?;
    let mut member = PendingEnrollment::prepare(&offer, &owner.device().fingerprint(), now)?;
    let accepted = owner.accept_enrollment(member.request_card(), &member.fingerprint(), now)?;
    let passphrase = SecretString::from("Synthetic second coding device passphrase");
    let mut store = member.complete(&directory.join("member.db"), &passphrase, &accepted, now)?;
    store.establish_trust(trust)?;
    Ok(store)
}

struct ReviewedTask {
    store: Arc<Mutex<ProjectStore>>,
    source: NoteAnchor,
    private: NoteAnchor,
    baseline: NoteAnchor,
    oid: String,
}

impl ReviewedTask {
    fn prepare(mut project: ProjectStore, title: &str, brief: &str) -> Result<Self> {
        let plan = project.create_plan(title)?;
        let page = project.create_page(plan.id, "Coding brief", [project.device()].into())?;
        let source = project.add_paragraph(page.id, brief)?.anchor;
        let page = project.create_page(plan.id, "Private scratch", [project.device()].into())?;
        let private = project
            .add_paragraph(page.id, &format!("Synthetic private scratch for {title}"))?
            .anchor;
        let page = project.create_page(plan.id, "Git checkout", [project.device()].into())?;
        let preview = project.preview_repository(page.id, Path::new("/work/baseline"))?;
        let baseline = project.import_repository(&preview)?.anchor;
        let oid = project
            .approved_repository_commit(baseline)?
            .ok_or("the local checkout was not pinned during review")?;
        Ok(Self {
            store: Arc::new(Mutex::new(project)),
            source,
            private,
            baseline,
            oid,
        })
    }

    fn refuses_other_result(&self, other: TaskId) -> Result<()> {
        let mut project = self.store.lock().map_err(|_| "Project lock lost")?;
        require(
            list_agent_task_results(&mut project, other)?.is_empty(),
            "an enrolled device could see the other reviewer’s private Agent results",
        )
    }
}

struct Work<'a> {
    case: &'static str,
    task: TaskId,
    holder: AgentId,
    source: NoteAnchor,
    excluded: [NoteAnchor; 2],
    baseline: NoteAnchor,
    oid: &'a str,
    stock_codex: bool,
}

impl Work<'_> {
    fn run(
        &self,
        endpoint: &Path,
        directory: &Path,
        store: &Arc<Mutex<ProjectStore>>,
    ) -> Result<()> {
        let (chain, revoke) = self.authorize(store)?;
        let mut coordinator = Broker::start(chain)?;
        let mut coordinator_link = if self.stock_codex {
            TaskClient::Codex(codex::Client::open(endpoint, &coordinator)?)
        } else {
            TaskClient::Sprawling(connected(endpoint, directory, &coordinator)?)
        };
        let secondary = self.delegate(&mut coordinator_link, &mut coordinator)?;
        let mut secondary = Broker::start(secondary.session)?;
        let mut secondary_link = TaskClient::Sprawling(connected(endpoint, directory, &secondary)?);
        let worker = self.delegate(&mut secondary_link, &mut secondary)?;
        require(
            worker.holder == self.holder && worker.task == self.task,
            "signed delegation was dispatched to the wrong Worker",
        )?;
        let worker = Broker::start(worker.session)?;
        let mut connection = TaskClient::Sprawling(connected(endpoint, directory, &worker)?);
        require(
            tool_names(&mut connection)? == ["paragraph_get", "result_return"],
            "Worker tool list exceeded the approved action scope",
        )?;
        require(
            connection.call("child_result_get", &json!({}))?.get("code")
                == Some(&json!("E_CAPABILITY_ACTION")),
            "Worker could retrieve a result without a child-result grant",
        )?;
        for excluded in self.excluded {
            require(
                connection
                    .call("paragraph_get", &selector(excluded))?
                    .get("code")
                    == Some(&json!("E_CAPABILITY_RESOURCE")),
                "Worker could read an unapproved passage in the same Project",
            )?;
        }
        let passage = connection.call("paragraph_get", &selector(self.source))?;
        let approved = passage
            .get("body")
            .and_then(Value::as_str)
            .ok_or("approved coding passage was unavailable")?;
        let report = run_mei(approved)?;
        let refused = connection.call(
            "result_return",
            &json!({"request_key": key(3), "body": report, "git_oid": "0".repeat(40)}),
        )?;
        require(
            refused.get("code") == Some(&json!("E_GIT_SCOPE")),
            "Worker could return a Git revision outside its signed approval",
        )?;
        let returned = json!({
            "request_key": key(3), "body": report, "status": "completed", "git_oid": self.oid,
        });
        let response = connection.call("result_return", &returned)?;
        let retried = connection.call("result_return", &returned)?;
        let receipt = response
            .get("receipt")
            .and_then(Value::as_str)
            .ok_or("missing Worker review receipt")?;
        require(
            retried.get("receipt") == Some(&json!(receipt))
                && retried.get("replayed") == Some(&json!(true)),
            "Worker retry duplicated a reviewed result",
        )?;
        let secondary = self.forward(&mut secondary_link, receipt, &report)?;
        let coordinator = self.forward(&mut coordinator_link, &secondary, &report)?;
        if self.stock_codex {
            println!(
                "Stock Codex app-server delegated to the Designer and returned the Mei report"
            );
        }
        self.review(store, &coordinator, &report, revoke)?;
        require(
            tool_names(&mut connection)?.is_empty(),
            "revoking the Coordinator retained Worker tools",
        )?;
        drop((coordinator_link, secondary_link));
        Ok(())
    }

    fn authorize(
        &self,
        store: &Arc<Mutex<ProjectStore>>,
    ) -> Result<(
        CapabilitySession,
        kasanagi::capability::CapabilityRevocation,
    )> {
        let mut project = store.lock().map_err(|_| "Project lock lost")?;
        let now = fixture_time()?;
        let mut chain = None;
        for (holder, seconds) in [
            (self.holder.0, 45),
            (self.holder.0 - 1, 60),
            (self.holder.0 - 2, 75),
        ] {
            let mut actions = [
                CapabilityAction::ParagraphGet,
                CapabilityAction::ResultReturn,
            ]
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>();
            if chain.is_some() {
                actions.insert(CapabilityAction::TaskDelegate);
                actions.insert(CapabilityAction::ChildResultGet);
            }
            chain = Some(Box::new(GrantScope {
                holder: AgentId(holder),
                task: self.task,
                reviewer: project.device(),
                sources: vec![self.source, self.baseline],
                actions,
                discussion: None,
                child: chain,
                expires_at: PublicationTime(now.checked_add(seconds).ok_or("clock")?),
            }));
        }
        let grant = *chain.ok_or("missing coding chain")?;
        let token = issue_capability(&mut project, grant, PublicationTime(now))?;
        let revoke = token.revocation();
        Ok((CapabilitySession::open(Arc::clone(store), token), revoke))
    }

    fn delegate(
        &self,
        client: &mut TaskClient,
        broker: &mut Broker,
    ) -> Result<kasanagi::capability::ChildLaunch> {
        require(
            tool_names(client)?
                == [
                    "child_result_get",
                    "paragraph_get",
                    "result_return",
                    "task_delegate",
                ],
            "Coordinator or Secondary tools exceeded the approved action scope",
        )?;
        let brief = client.call("paragraph_get", &selector(self.source))?;
        let baseline = client.call("paragraph_get", &selector(self.baseline))?;
        require(
            brief.get("body").and_then(Value::as_str).is_some()
                && baseline
                    .get("body")
                    .and_then(Value::as_str)
                    .is_some_and(|summary| summary.contains(self.oid)),
            "Coordinator or Secondary could not read the approved coding brief and Git revision",
        )?;
        let delegated = client.call("task_delegate", &json!({"request_key": key(1)}))?;
        let child = broker
            .take_next_child()?
            .ok_or("the signed coding handoff was not available")?;
        require(
            delegated.get("receipt") == Some(&json!(child.receipt))
                && child.task == self.task
                && broker.take_next_child()?.is_none(),
            "the signed coding handoff changed or was claimable twice",
        )?;
        Ok(child)
    }

    fn forward(&self, parent: &mut TaskClient, receipt: &str, expected: &str) -> Result<String> {
        let reply = parent.call("child_result_get", &json!({}))?;
        let report = reply
            .get("report")
            .ok_or("parent could not read its child result")?;
        let sources = report["sources"]
            .as_array()
            .ok_or("missing child result source versions")?;
        require(
            report.get("receipt") == Some(&json!(receipt)),
            "parent received a different child receipt",
        )?;
        require(
            report.get("body") == Some(&json!(expected)),
            "parent received a different child report body",
        )?;
        require(
            report.get("stage") == Some(&json!("completed")),
            "parent did not receive the child's completed stage",
        )?;
        require(
            report.get("git_oid") == Some(&json!(self.oid)),
            "parent did not receive the child's approved Git revision",
        )?;
        require(
            sources.len() == 2
                && [self.source, self.baseline]
                    .into_iter()
                    .all(|anchor| sources.iter().any(|entry| has_source(entry, anchor))),
            "parent did not receive its child's exact two approved source versions",
        )?;
        let forwarded = parent.call(
            "result_return",
            &json!({
                "request_key": key(3),
                "body": report["body"],
                "child_receipt": receipt,
                "status": "completed",
                "git_oid": self.oid,
            }),
        )?;
        Ok(forwarded
            .get("receipt")
            .and_then(Value::as_str)
            .ok_or("parent did not return its child's report")?
            .to_owned())
    }

    fn review(
        &self,
        store: &Mutex<ProjectStore>,
        receipt: &str,
        report: &str,
        revoke: kasanagi::capability::CapabilityRevocation,
    ) -> Result<()> {
        let mut project = store.lock().map_err(|_| "Project lock lost")?;
        let reviewed = list_agent_task_results(&mut project, self.task)?;
        let result = reviewed
            .iter()
            .find(|result| result.receipt == receipt)
            .ok_or("the Coordinator's return was missing from human review")?;
        require(
            reviewed.len() == 3
                && result.holder == AgentId(self.holder.0 - 2)
                && result.child_receipt.is_some()
                && reviewed.iter().all(|actor| {
                    actor.body == report
                        && actor.stage == kasanagi::capability::ReportStage::Completed
                        && actor.git_oid.as_deref() == Some(self.oid)
                        && actor.sources.len() == 2
                        && actor.sources.contains(&self.source)
                        && actor.sources.contains(&self.baseline)
                }),
            "the reviewer did not receive the exact scoped patch and test report",
        )?;
        require(
            project.list_drafts(self.source)?.is_empty(),
            "Worker return unexpectedly created an editor draft",
        )?;
        let draft = adopt_agent_result(&mut project, result.receipt_id, self.source)?;
        let adopted = project.list_drafts(self.source)?;
        require(
            adopted
                .iter()
                .any(|entry| entry.id == draft && entry.body == report && !entry.published),
            "reviewer opt-in did not create an unpublished draft with the exact report",
        )?;
        let (test, patch) = result
            .body
            .split_once("\nGit patch:\n")
            .ok_or("the reviewed result did not include a Git patch")?;
        require(
            test.starts_with(&format!("Case: {}\nBase commit: {}\n", self.case, self.oid)),
            "the reviewed patch was attached to the wrong coding case",
        )?;
        std::fs::write(format!("/work/reviewed/{}.patch", self.case), patch)?;
        revoke_capability(&mut project, revoke)?;
        println!(
            "Authorized local reviewer received and adopted this unpublished Worker result:\n{report}"
        );
        Ok(())
    }
}

enum TaskClient {
    Sprawling(Sprawling),
    Codex(codex::Client),
}

impl TaskClient {
    fn list(&mut self) -> Result<Value> {
        match self {
            Self::Sprawling(client) => client.list(),
            Self::Codex(client) => client.list(),
        }
    }

    fn call(&mut self, name: &str, arguments: &Value) -> Result<Value> {
        match self {
            Self::Sprawling(client) => client.call(name, arguments),
            Self::Codex(client) => client.call(name, arguments),
        }
    }
}

fn tool_names(client: &mut TaskClient) -> Result<Vec<String>> {
    let listed = client.list()?;
    let tools = listed["tools"].as_array().ok_or("expected a tool list")?;
    let mut names = tools
        .iter()
        .filter_map(|entry| entry["name"].as_str().map(str::to_owned))
        .collect::<Vec<_>>();
    names.sort_unstable();
    Ok(names)
}

fn has_source(entry: &Value, anchor: NoteAnchor) -> bool {
    let expected = selector(anchor);
    ["page_id", "paragraph_id", "revision"]
        .into_iter()
        .all(|field| entry[field] == expected[field])
        && entry["page_version"]
            .as_str()
            .is_some_and(|version| version.len() == 16)
}

#[expect(
    clippy::disallowed_methods,
    reason = "the synthetic coding fixture launches Mei inside its disconnected namespace"
)]
fn run_mei(approved: &str) -> Result<String> {
    let mut fixture = Command::new("/usr/bin/python3")
        .args(["/tools/coding.py", "worker"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    fixture
        .stdin
        .take()
        .ok_or("coding fixture stdin unavailable")?
        .write_all(approved.as_bytes())?;
    let output = fixture.wait_with_output()?;
    require(
        output.status.success(),
        "the isolated Mei coding run failed",
    )?;
    Ok(String::from_utf8(output.stdout)?)
}
