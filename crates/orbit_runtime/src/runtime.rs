use deno_core::{JsRuntime, RuntimeOptions, anyhow, scope, v8};

pub struct Runtime {
    js: JsRuntime,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            js: JsRuntime::new(RuntimeOptions::default()),
        }
    }
}

impl Runtime {
    pub fn execute(
        &mut self,
        name: &str,
        source_code: &str,
    ) -> anyhow::Result<v8::Global<v8::Value>> {
        let result = self
            .js
            .execute_script(name.to_owned(), source_code.to_owned())?;

        Ok(result)
    }

    pub fn to_string(&mut self, global: v8::Global<v8::Value>) -> anyhow::Result<String> {
        scope!(scope, &mut self.js);
        v8::tc_scope!(let tc, scope);

        let local = v8::Local::new(tc, global);
        match local.to_string(tc) {
            Some(s) => Ok(s.to_rust_string_lossy(tc)),
            None => {
                let msg = tc
                    .exception()
                    .map(|e| e.to_rust_string_lossy(tc))
                    .unwrap_or_else(|| "unknown error".into());
                Err(anyhow::anyhow!(
                    "could not convert JS value to string: {msg}"
                ))
            }
        }
    }

    pub fn execute_to_string(&mut self, name: &str, source_code: &str) -> anyhow::Result<String> {
        let global = self.execute(name, source_code)?;
        let result = self.to_string(global)?;

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use deno_core::anyhow::Ok;

    use super::*;

    fn eval(code: &str) -> anyhow::Result<String> {
        let mut rt = Runtime::default();
        let global = rt.execute("main.js", code)?;
        let result = rt.to_string(global)?;

        Ok(result)
    }

    #[test]
    fn evaluate_expression() -> anyhow::Result<()> {
        assert_eq!(eval("2 + 3").unwrap(), "5");
        assert_eq!(eval("10 - 3").unwrap(), "7");
        assert_eq!(eval("2 * 2").unwrap(), "4");
        assert_eq!(eval("16 / 4").unwrap(), "4");

        Ok(())
    }

    #[test]
    fn failed_conversion_is_err() {
        let error = eval("({ toString() { throw new Error('boom') } })").unwrap_err();
        assert!(error.to_string().contains("boom"));
    }

    #[test]
    fn runtimes_are_isolated() {
        let _ = eval("globalThis.secret = 'a'; 'set'");

        assert_eq!(eval("typeof globalThis.secret").unwrap(), "undefined");
    }

    #[test]
    fn recovers_after_error() {
        let mut rt = Runtime::default();
        assert!(
            rt.execute_to_string("test.js", "throw new Error('x')")
                .is_err()
        );
        assert_eq!(rt.execute_to_string("test.js", "'ok'").unwrap(), "ok");
    }
}
