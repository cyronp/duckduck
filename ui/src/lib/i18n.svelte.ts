// The page's words in each language. `t()` reads the current language, which
// is reactive state: templates and `$derived`s that call it re-render when
// the language changes. main.ts sets it from the saved settings.

export type Lang = 'en' | 'pt-BR';

/** The choices on the settings page, each named in its own language. */
export const LANGUAGES: { code: Lang; name: string }[] = [
  { code: 'en', name: 'English' },
  { code: 'pt-BR', name: 'Português (Brasil)' },
];

const en = {
  // The duck and its chatbox.
  'duck.tasks': 'Tasks',
  'duck.overdue': '{n} overdue',
  'duck.close': 'Close',
  'duck.closeLabel': 'Close the duck (it stays in the tray)',
  'duck.poke': 'Poke the duck',
  'duck.panicking': 'Duck panicking',
  'duck.looking': 'Duck looking {mood}',
  'mood.happy': 'chill',
  'mood.proud': 'proud',
  'mood.alert': 'heads up',
  'mood.worried': 'worried',
  'mood.desperate': 'panic!',
  'mood.sleeping': 'zzz',

  // Shared.
  'common.back': 'Back',
  'common.cancel': 'Cancel',
  'common.save': 'Save',
  'common.saving': 'Saving…',
  'common.edit': 'Edit',
  'common.yes': 'Yes',
  'common.no': 'No',
  'common.optional': '(optional)',

  // The task list.
  'panel.tasks': 'Tasks',
  'panel.add': '+ Add task',
  'panel.close': 'Close tasks',
  'panel.settings': 'Settings',
  'list.empty': 'No tasks yet. Quack!',
  'list.markDone': 'Mark “{title}” as done',
  'list.markNotDone': 'Mark “{title}” as not done',
  'list.markDoneNotion': 'Mark “{title}” as done in Notion',
  'list.markNotDoneNotion': 'Mark “{title}” as not done in Notion',
  'list.doneNotionToo': 'Mark as done in Notion too',
  'list.notDoneNotionToo': 'Mark as not done in Notion too',
  'list.openNotion': 'Open “{title}” in Notion',
  'list.details': 'Details',
  'list.detailsOf': 'Show details of “{title}”',

  // Times and statuses.
  'time.justNow': 'just now',
  'time.ago': '{span} ago',
  'time.dueNow': 'due now',
  'time.overdue': '{span} overdue',
  'time.in': 'in {span}',
  'status.done': 'Done',
  'status.overdue': 'Overdue',
  'status.dueSoon': 'Due soon',
  'status.todo': 'To do',

  // A task's view.
  'detail.openNotion': 'Open in Notion',
  'detail.start': 'Start',
  'detail.due': 'Due',
  'detail.added': 'Added',
  'detail.done': 'Done',
  'detail.doneHint': "Notion doesn't record when a task was done: this is when the app saw it done",
  'detail.description': 'Description',
  'detail.delete': 'Delete',
  'detail.reallyDelete': 'Really delete?',

  // The task forms.
  'form.new': 'New task',
  'form.edit': 'Edit task',
  'form.title': 'What needs doing?',
  'form.titlePlaceholder': 'Feed the duck…',
  'form.description': 'Description',
  'form.descriptionPlaceholder': 'Details, links, steps…',
  'form.start': 'Start',
  'form.due': 'Due',
  'form.add': 'Add task',
  'form.nothingEditable': 'Nothing here can be edited from the app.',
  'form.savedToNotion': 'Saved to Notion',
  'field.end': '{name} end',
  'field.noOptions': 'No options yet: add some in Notion.',
  'field.time': 'Time',
  'field.endDate': 'End date',
  'field.clear': 'Clear',
  'field.notANumber': '“{name}” must be a number',

  // The settings page.
  'settings.title': 'Settings',
  'settings.general': 'General',
  'settings.autostart': 'Open on startup',
  'settings.autostartHint': 'Start the duck when you sign in to your computer.',
  'settings.language': 'Language',
  'settings.notion': 'Notion sync',

  // Notion.
  'notion.pullingFrom': 'Pulling tasks from',
  'notion.every': 'every 5 minutes. Checking one off or editing it here saves the change to Notion too.',
  'notion.dueDate': 'Due date',
  'notion.noDate': 'no date property',
  'notion.done': 'Done',
  'notion.noDone': 'no checkbox or status',
  'notion.lastSync': 'Last sync',
  'notion.syncing': 'Syncing…',
  'notion.never': 'never',
  'notion.disconnect': 'Disconnect',
  'notion.syncNow': 'Sync now',
  'notion.step1a': 'Create an integration at',
  'notion.step1b': 'and copy its secret.',
  'notion.step2a': 'In your tasks database:',
  'notion.connections': 'Connections',
  'notion.step2b': 'add it.',
  'notion.step3': "Paste the secret and the database's link below.",
  'notion.secret': 'Integration secret',
  'notion.link': 'Database link',
  'notion.connect': 'Connect',
  'notion.connecting': 'Connecting…',
};

export type Key = keyof typeof en;

const ptBR: Record<Key, string> = {
  'duck.tasks': 'Tarefas',
  'duck.overdue': '{n} atrasadas',
  'duck.close': 'Fechar',
  'duck.closeLabel': 'Fechar o pato (ele continua na bandeja)',
  'duck.poke': 'Cutucar o pato',
  'duck.panicking': 'Pato em pânico',
  'duck.looking': 'Pato {mood}',
  'mood.happy': 'de boa',
  'mood.proud': 'orgulhoso',
  'mood.alert': 'atenção',
  'mood.worried': 'preocupado',
  'mood.desperate': 'pânico!',
  'mood.sleeping': 'zzz',

  'common.back': 'Voltar',
  'common.cancel': 'Cancelar',
  'common.save': 'Salvar',
  'common.saving': 'Salvando…',
  'common.edit': 'Editar',
  'common.yes': 'Sim',
  'common.no': 'Não',
  'common.optional': '(opcional)',

  'panel.tasks': 'Tarefas',
  'panel.add': '+ Nova tarefa',
  'panel.close': 'Fechar tarefas',
  'panel.settings': 'Configurações',
  'list.empty': 'Nenhuma tarefa ainda. Quack!',
  'list.markDone': 'Marcar “{title}” como concluída',
  'list.markNotDone': 'Marcar “{title}” como não concluída',
  'list.markDoneNotion': 'Marcar “{title}” como concluída no Notion',
  'list.markNotDoneNotion': 'Marcar “{title}” como não concluída no Notion',
  'list.doneNotionToo': 'Marcar como concluída no Notion também',
  'list.notDoneNotionToo': 'Marcar como não concluída no Notion também',
  'list.openNotion': 'Abrir “{title}” no Notion',
  'list.details': 'Detalhes',
  'list.detailsOf': 'Ver detalhes de “{title}”',

  'time.justNow': 'agora mesmo',
  'time.ago': 'há {span}',
  'time.dueNow': 'vence agora',
  'time.overdue': '{span} atrasada',
  'time.in': 'em {span}',
  'status.done': 'Concluída',
  'status.overdue': 'Atrasada',
  'status.dueSoon': 'Vence logo',
  'status.todo': 'A fazer',

  'detail.openNotion': 'Abrir no Notion',
  'detail.start': 'Início',
  'detail.due': 'Prazo',
  'detail.added': 'Criada',
  'detail.done': 'Concluída',
  'detail.doneHint': 'O Notion não registra quando uma tarefa foi concluída: esta é a hora em que o app a viu concluída',
  'detail.description': 'Descrição',
  'detail.delete': 'Excluir',
  'detail.reallyDelete': 'Excluir mesmo?',

  'form.new': 'Nova tarefa',
  'form.edit': 'Editar tarefa',
  'form.title': 'O que precisa ser feito?',
  'form.titlePlaceholder': 'Alimentar o pato…',
  'form.description': 'Descrição',
  'form.descriptionPlaceholder': 'Detalhes, links, passos…',
  'form.start': 'Início',
  'form.due': 'Prazo',
  'form.add': 'Adicionar',
  'form.nothingEditable': 'Nada aqui pode ser editado pelo app.',
  'form.savedToNotion': 'Salvo no Notion',
  'field.end': 'Fim de {name}',
  'field.noOptions': 'Ainda sem opções: adicione algumas no Notion.',
  'field.time': 'Horário',
  'field.endDate': 'Data final',
  'field.clear': 'Limpar',
  'field.notANumber': '“{name}” precisa ser um número',

  'settings.title': 'Configurações',
  'settings.general': 'Geral',
  'settings.autostart': 'Abrir ao iniciar',
  'settings.autostartHint': 'Abre o pato quando você entra no computador.',
  'settings.language': 'Idioma',
  'settings.notion': 'Sincronizar com o Notion',

  'notion.pullingFrom': 'Buscando tarefas de',
  'notion.every': 'a cada 5 minutos. Concluir ou editar uma tarefa aqui salva a mudança no Notion também.',
  'notion.dueDate': 'Prazo',
  'notion.noDate': 'nenhuma propriedade de data',
  'notion.done': 'Concluída',
  'notion.noDone': 'nenhuma caixa de seleção ou status',
  'notion.lastSync': 'Última sincronização',
  'notion.syncing': 'Sincronizando…',
  'notion.never': 'nunca',
  'notion.disconnect': 'Desconectar',
  'notion.syncNow': 'Sincronizar agora',
  'notion.step1a': 'Crie uma integração em',
  'notion.step1b': 'e copie o segredo dela.',
  'notion.step2a': 'No seu banco de dados de tarefas:',
  'notion.connections': 'Conexões',
  'notion.step2b': 'adicione-a.',
  'notion.step3': 'Cole o segredo e o link do banco de dados abaixo.',
  'notion.secret': 'Segredo da integração',
  'notion.link': 'Link do banco de dados',
  'notion.connect': 'Conectar',
  'notion.connecting': 'Conectando…',
};

const messages: Record<Lang, Record<Key, string>> = { en, 'pt-BR': ptBR };

let current = $state<Lang>('en');

/** The current language. */
export const lang = () => current;

export function setLang(code: string) {
  current = code === 'pt-BR' ? 'pt-BR' : 'en';
  document.documentElement.lang = current;
}

/** The text for `key`, with `{name}` placeholders filled from `vars`. */
export function t(key: Key, vars: Record<string, string | number> = {}): string {
  return messages[current][key].replace(/\{(\w+)\}/g, (all, name) =>
    name in vars ? String(vars[name]) : all,
  );
}
