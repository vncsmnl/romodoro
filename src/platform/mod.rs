//! Integração com o sistema operacional. Nenhuma função aqui bloqueia a interface.

use crate::core::Stage;

/// Prepara a identidade do app no sistema (AUMID no Windows). Chamar uma vez, antes da janela.
pub fn init() {}

/// Avisa o fim de `completed` em segundo plano: notificação e som.
/// `on_failure` recebe o texto do aviso, em outra thread, se a notificação não for entregue.
pub fn notify_completion(
    completed: Stage,
    next: Stage,
    on_failure: impl FnOnce(String) + Send + 'static,
) {
    let _ = (completed, next, on_failure);
}
