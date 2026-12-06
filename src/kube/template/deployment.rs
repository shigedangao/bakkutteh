use super::TemplateSpecOps;
use k8s_openapi::api::batch::v1::JobTemplateSpec;
use k8s_openapi::api::{apps::v1::Deployment, batch::v1::JobSpec};

impl TemplateSpecOps for Deployment {
    fn get_template_spec(&mut self) -> Option<JobTemplateSpec> {
        if let Some(spec) = self.spec.template.spec.as_mut() {
            spec.restart_policy = Some("Never".to_string());

            return Some(JobTemplateSpec {
                metadata: self.spec.template.metadata.clone(),
                spec: Some(JobSpec {
                    template: self.spec.template.clone(),
                    ..Default::default()
                }),
            });
        }

        None
    }
}
