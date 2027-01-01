//! The accounts that the search starts from.

use super::{Finder, Found};
use crate::{Account, Fault, Lead, Service, reading::Reading};

impl Finder<'_> {
    /// The accounts that are surely the developer's from what the app says.
    pub(super) fn starts(&self, lead: &Lead) -> Result<Vec<Found>, Fault> {
        let starts = lead.starts();
        if !lead.is_proven() {
            let Some(first) = self.naming(lead)? else {
                return Ok(Vec::new());
            };
            // The others, where that one leads to them too.
            let mut found = self.read(lead, vec![first]);
            let others = starts.into_iter().filter(|start| {
                found.iter().any(|found| {
                    let leads = |read: &Reading| read.leads_to(start);
                    !found.account.is(start) && found.read.as_ref().is_ok_and(leads)
                })
            });
            let others = self.read(lead, others.collect());
            for other in others {
                other.join(&mut found);
            }
            return Ok(found);
        }
        let mut found = self.read(lead, starts);
        for found in found.iter_mut().filter(|found| found.read.is_err()) {
            self.look_further(lead, found);
        }
        let first = found.iter().find_map(|found| found.read.clone().err());
        // Who signed in with an account has proven nothing of the domain in
        // the app's ID, which can have another owner by now.
        let accounts: Vec<Account> = found.iter().map(|found| found.account.clone()).collect();
        found.retain(|found| {
            let known = |read: &Reading| {
                let mut others = accounts.iter().filter(|other| !other.is(&found.account));
                read.is_named() || others.any(|other| read.leads_to(other))
            };
            let is_site = found.account.service() == Service::Website;
            !is_site
                || !lead.is_signed()
                || lead.is_projects()
                || found.read.as_ref().is_ok_and(known)
        });
        match first {
            Some(fault @ Fault::Unreachable(..)) if found.iter().all(Found::is_gone) => Err(fault),
            _ => Ok(found),
        }
    }

    /// Reads another page of a website whose first page is not there: an ID
    /// has `example.org` where only `app.example.org` is a server.
    fn look_further(&self, lead: &Lead, found: &mut Found) {
        if found.account.service() != Service::Website {
            return;
        }
        let pages = lead.witnesses(&found.account);
        for account in pages.iter().filter_map(Account::of) {
            let read = Reading::of(self.web, lead, &account);
            if read.is_ok() {
                *found = Found { account, read };
                return;
            }
        }
    }

    /// The first of the accounts to start from that names the app itself.
    fn naming(&self, lead: &Lead) -> Result<Option<Account>, Fault> {
        let mut unreachable = None;
        for account in lead.starts() {
            for page in lead.witnesses(&account) {
                match self.web.get(&page, Reading::most()) {
                    Ok(answer) => {
                        let html = answer.text();
                        let is_site = account.service() == Service::Website;
                        let links = || is_site && lead.is_source_in(answer.from(), &html);
                        if lead.is_app_in(&html) || links() {
                            return Ok(Some(account));
                        }
                    }
                    Err(fault @ Fault::Unreachable(..)) => unreachable = Some(fault),
                    _ => {}
                }
            }
        }
        unreachable.map_or(Ok(None), Err)
    }
}
