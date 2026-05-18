use lettre::{
    message::{header::ContentType, Mailbox, MultiPart, SinglePart},
    transport::smtp::{authentication::Credentials, AsyncSmtpTransport},
    AsyncTransport, Message, Tokio1Executor,
};

use crate::{
    cata_log,
    meltdown::{MeltDown, MeltType},
    structs::vendored::{config::EmailConfig, services::email::*},
};

impl Email {
    pub fn new(cfg: &EmailConfig) -> Result<Email, MeltDown> {
        let from: Mailbox = cfg
            .from
            .parse()
            .map_err(|e: lettre::address::AddressError| MeltDown::new(MeltType::ConfigurationError, format!("SMTP from not a valid mailbox: {}", cfg.from)).with_source(e))?;

        let creds = Credentials::new(cfg.user.clone(), cfg.pass.clone());

        let builder = if cfg.tls {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&cfg.host).map_err(|e| MeltDown::new(MeltType::ConfigurationError, format!("SMTP starttls relay setup failed for {}", cfg.host)).with_source(e))?
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&cfg.host)
        };

        let transport = builder.port(cfg.port).credentials(creds).build();
        cata_log!(Info, format!("smtp transport configured: {}:{} tls={}", cfg.host, cfg.port, cfg.tls));
        Ok(Email { transport, from })
    }

    pub async fn send_text(&self, to: &str, subject: &str, body_text: &str) -> Result<(), MeltDown> {
        let to_mb = self.parse_recipient(to)?;
        let message = Message::builder()
            .from(self.from.clone())
            .to(to_mb)
            .subject(subject)
            .header(ContentType::TEXT_PLAIN)
            .body(body_text.to_string())
            .map_err(|e| MeltDown::new(MeltType::SerializationFailed, "build text message").with_source(e))?;
        self.dispatch(message).await
    }

    pub async fn send_multipart(&self, to: &str, subject: &str, body_text: &str, body_html: &str) -> Result<(), MeltDown> {
        let to_mb = self.parse_recipient(to)?;
        let message = Message::builder()
            .from(self.from.clone())
            .to(to_mb)
            .subject(subject)
            .multipart(
                MultiPart::alternative()
                    .singlepart(SinglePart::builder().header(ContentType::TEXT_PLAIN).body(body_text.to_string()))
                    .singlepart(SinglePart::builder().header(ContentType::TEXT_HTML).body(body_html.to_string())),
            )
            .map_err(|e| MeltDown::new(MeltType::SerializationFailed, "build multipart message").with_source(e))?;
        self.dispatch(message).await
    }

    fn parse_recipient(&self, to: &str) -> Result<Mailbox, MeltDown> {
        to.parse()
            .map_err(|e: lettre::address::AddressError| MeltDown::validation_failed_field("to", format!("invalid recipient: {}", to)).with_source(e))
    }

    async fn dispatch(&self, message: Message) -> Result<(), MeltDown> {
        match self.transport.send(message).await {
            Ok(resp) => {
                drop(resp);
                Ok(())
            }
            Err(e) => Err(map_smtp_error(e)),
        }
    }
}

fn map_smtp_error(err: lettre::transport::smtp::Error) -> MeltDown {
    let is_auth = err.is_permanent() || err.is_client();
    let transient = !is_auth;
    MeltDown::new(MeltType::ExternalServiceError, format!("smtp send failed: {}", err)).with_source(err).mark_transient(transient)
}
