use super::EnvironmentState;
use crate::state::EnvironmentEvent;
use gpui_kit::Context;
use zest_core::models::{EnvironmentVariable, GLOBALS_ENV_ID};

impl EnvironmentState {
    pub(crate) fn modify_variables(
        &mut self,
        env_id: &str,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut Vec<EnvironmentVariable>) -> Option<()>,
    ) {
        let Some(env) = self.environment_mut(env_id) else {
            return;
        };
        if edit(&mut env.variables).is_some() {
            let name = env.storage_name().to_string();
            self.invalidate_cache();
            cx.emit(EnvironmentEvent::EnvironmentModified(name));
            cx.notify();
        }
    }

    pub fn update_variable_key(
        &mut self,
        env_id: &str,
        idx: usize,
        new_key: String,
        cx: &mut Context<Self>,
    ) {
        self.modify_variables(env_id, cx, |vars| {
            vars.get_mut(idx)?.key = new_key;
            Some(())
        });
    }

    pub fn update_variable_initial_value(
        &mut self,
        env_id: &str,
        idx: usize,
        new_val: String,
        cx: &mut Context<Self>,
    ) {
        self.modify_variables(env_id, cx, |vars| {
            vars.get_mut(idx)?.initial_value = new_val;
            Some(())
        });
    }

    pub fn update_variable_current_value(
        &mut self,
        env_id: &str,
        idx: usize,
        new_val: String,
        cx: &mut Context<Self>,
    ) {
        self.modify_variables(env_id, cx, |vars| {
            vars.get_mut(idx)?.current_value = new_val;
            Some(())
        });
    }

    pub fn toggle_variable_secret(&mut self, env_id: &str, idx: usize, cx: &mut Context<Self>) {
        self.modify_variables(env_id, cx, |vars| {
            let variable = vars.get_mut(idx)?;
            variable.secret = !variable.secret;
            Some(())
        });
    }

    pub fn add_variable(&mut self, env_id: &str, cx: &mut Context<Self>) {
        self.add_variable_with_key(env_id, String::new(), cx);
    }

    pub fn add_variable_with_key(&mut self, env_id: &str, key: String, cx: &mut Context<Self>) {
        self.modify_variables(env_id, cx, |vars| {
            vars.push(EnvironmentVariable {
                key,
                ..Default::default()
            });
            Some(())
        });
    }

    pub fn resolve_variable_env_id(&self, var_name: &str) -> String {
        self.active_environment()
            .into_iter()
            .chain(std::iter::once(&self.global_environment))
            .chain(&self.environments)
            .find(|env| env.variables.iter().any(|v| v.key == var_name))
            .map(|env| env.id.clone())
            .or_else(|| self.active_environment_id.clone())
            .unwrap_or_else(|| GLOBALS_ENV_ID.to_string())
    }

    pub fn has_variable(&self, env_id: &str, var_name: &str) -> bool {
        self.environment(env_id)
            .is_some_and(|env| env.variables.iter().any(|v| v.key == var_name))
    }

    pub fn delete_variable(&mut self, env_id: &str, idx: usize, cx: &mut Context<Self>) {
        self.modify_variables(env_id, cx, |vars| {
            vars.get(idx)?;
            vars.remove(idx);
            Some(())
        });
    }
}
