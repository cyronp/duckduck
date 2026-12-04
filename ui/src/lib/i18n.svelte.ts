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
  'duck.napNotice': "I'll take a nap 💤 Click my icon in the tray to call me back.",
  'duck.looking': 'Duck: {mood}',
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
  'panel.close': 'Minimize tasks',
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
  'list.noMatch': 'Nothing here. Quack!',
  'list.noDate': 'no date',
  'list.doneAt': 'done {when}',

  // The list's views.
  'group.overdue': 'Overdue',
  'group.today': 'Today',
  'group.week': 'Next 7 days',
  'group.later': 'Later',
  'group.none': 'No date',
  'group.done': 'Done',
  'filter.label': 'Filter tasks',
  'filter.open': 'Open',
  'filter.late': 'Late',
  'filter.today': 'Today',
  'filter.notion': 'Notion',
  'filter.done': 'Done',
  'search.placeholder': { one: 'Search 1 task', other: 'Search {n} tasks' },
  'search.label': 'Search tasks',
  'agenda.yesterday': 'Yesterday',
  'agenda.today': 'Today',
  'agenda.tomorrow': 'Tomorrow',
  'agenda.now': 'Now',
  'agenda.allDay': 'all day',
  'agenda.someday': 'Someday',
  'agenda.late': '↑ {n} late',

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

  // The first-run onboarding.
  'onboarding.step': 'Step {n} of 3',
  'onboarding.duck': 'The Duck Duck mascot, a yellow pixel duck',
  'onboarding.intro':
    'A little duck that lives on your taskbar and keeps an eye on your tasks. It tells you what’s coming up, worries when things run late and cheers when you get them done.',
  'onboarding.start': 'Get started',
  'onboarding.next': 'Next',
  'onboarding.viewAsk': 'How do you like to see your list?',
  'onboarding.viewTitle': 'Pick a view for your tasks',
  'onboarding.viewHint': 'Press Tasks on the duck’s chatbox to open them. You can switch any time in Settings.',
  'onboarding.notionTitle': 'Bring your tasks from Notion?',
  'onboarding.notionText':
    'The duck pulls tasks from your Notion databases every 5 minutes; connect as many as you like. Checking one off or editing it here saves the change to Notion too.',
  'onboarding.skip': 'Skip for now',
  'onboarding.doneTitle': 'You’re all set!',
  'onboarding.doneText':
    'The duck now lives at the bottom-right of your screen, on the taskbar. Press Tasks in its chatbox to open your list.',
  'onboarding.go': 'Let’s go',

  // The settings page.
  'settings.title': 'Settings',
  'settings.general': 'General',
  'settings.autostart': 'Open on startup',
  'settings.autostartHint': 'Start the duck when you sign in to your computer.',
  'settings.language': 'Language',
  'settings.view': 'Task list',
  'settings.duck': 'Duck & reminders',
  'settings.nap': 'Nap when idle',
  'settings.napHint': "Hides after this long without being pointed at, clicked or used. Reminders and the tray icon bring it back.",
  'settings.napNever': 'Never',
  'settings.minutes': '{n} min',
  'settings.reminders': 'Remind me before a due date',
  'settings.remindersHint': "The duck comes out to tell you. If it's closed, or you're in a fullscreen app, you get a Windows notification.",
  'settings.oneDay': '1 day',
  'settings.hours': '{n} h',
  'view.grouped': 'Grouped',
  'view.groupedHint': 'Folds into Overdue, Today, Next 7 days…',
  'view.filters': 'Search & filters',
  'view.filtersHint': 'Search, tabs, and the date under each task.',
  'view.agenda': 'Agenda',
  'view.agendaHint': 'A timeline by day that opens at now.',
  'settings.notion': 'Notion sync',

  // Notion.
  'notion.intro': 'Tasks come from these databases every 5 minutes. Checking one off or editing it here saves the change to Notion too.',
  'notion.addAnother': '+ Add another database',
  'notion.openDatabase': 'Open “{title}” in Notion',
  'notion.remove': 'Remove',
  'notion.reallyRemove': 'Remove it and its tasks?',
  'notion.open': 'open',
  'notion.overdue': 'overdue',
  'notion.doneCount': 'done',
  'notion.secretFrom': 'Same secret as “{title}”',
  'notion.newSecret': 'A new secret…',
  'notion.newSecretLabel': 'New integration secret',
  'notion.dueDate': 'Due date',
  'notion.noDate': 'no date property',
  'notion.done': 'Done',
  'notion.noDone': 'no checkbox or status',
  'notion.lastSync': 'Last sync',
  'notion.syncing': 'Syncing…',
  'notion.never': 'never',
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

/**
 * A text, or one per count when it holds a number: `one` when the `n` passed
 * to `t()` is 1, `other` for every other `n`.
 */
type Message = string | { one: string; other: string };

const ptBR: Record<Key, Message> = {
  'duck.tasks': 'Tarefas',
  'duck.overdue': { one: '1 atrasada', other: '{n} atrasadas' },
  'duck.close': 'Fechar',
  'duck.closeLabel': 'Fechar o pato (ele continua na área de notificação)',
  'duck.poke': 'Cutucar o pato',
  'duck.panicking': 'Pato em pânico',
  'duck.napNotice': 'Vou tirar um cochilo 💤 Clique no meu ícone na área de notificação para me chamar.',
  'duck.looking': 'Pato: {mood}',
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
  'panel.close': 'Minimizar tarefas',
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
  'list.noMatch': 'Nada por aqui. Quack!',
  'list.noDate': 'sem data',
  'list.doneAt': 'concluída em {when}',

  'group.overdue': 'Atrasadas',
  'group.today': 'Hoje',
  'group.week': 'Próximos 7 dias',
  'group.later': 'Depois',
  'group.none': 'Sem data',
  'group.done': 'Concluídas',
  'filter.label': 'Filtrar tarefas',
  'filter.open': 'Abertas',
  'filter.late': 'Atrasadas',
  'filter.today': 'Hoje',
  'filter.notion': 'Notion',
  'filter.done': 'Concluídas',
  'search.placeholder': { one: 'Buscar em 1 tarefa', other: 'Buscar em {n} tarefas' },
  'search.label': 'Buscar tarefas',
  'agenda.yesterday': 'Ontem',
  'agenda.today': 'Hoje',
  'agenda.tomorrow': 'Amanhã',
  'agenda.now': 'Agora',
  'agenda.allDay': 'o dia todo',
  'agenda.someday': 'Algum dia',
  'agenda.late': { one: '↑ 1 atrasada', other: '↑ {n} atrasadas' },

  'time.justNow': 'agora mesmo',
  'time.ago': 'há {span}',
  'time.dueNow': 'vence agora',
  'time.overdue': '{span} de atraso',
  'time.in': 'em {span}',
  'status.done': 'Concluída',
  'status.overdue': 'Atrasada',
  'status.dueSoon': 'Vence em breve',
  'status.todo': 'A fazer',

  'detail.openNotion': 'Abrir no Notion',
  'detail.start': 'Início',
  'detail.due': 'Prazo',
  'detail.added': 'Criada',
  'detail.done': 'Concluída',
  'detail.doneHint': 'O Notion não registra quando uma tarefa é concluída; este é o momento em que o app percebeu a conclusão',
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

  'onboarding.step': 'Passo {n} de 3',
  'onboarding.duck': 'O mascote do Duck Duck, um pato amarelo de pixel',
  'onboarding.intro':
    'Um patinho que mora na sua barra de tarefas e fica de olho nas suas tarefas. Ele avisa o que está chegando, se preocupa quando algo atrasa e comemora quando você dá conta delas.',
  'onboarding.start': 'Começar',
  'onboarding.next': 'Próximo',
  'onboarding.viewAsk': 'Como você gosta de ver sua lista?',
  'onboarding.viewTitle': 'Escolha como ver suas tarefas',
  'onboarding.viewHint': 'Clique em Tarefas no balão do pato para abri-las. Dá para trocar quando quiser nas Configurações.',
  'onboarding.notionTitle': 'Trazer suas tarefas do Notion?',
  'onboarding.notionText':
    'O pato busca tarefas dos seus bancos de dados do Notion a cada 5 minutos; conecte quantos quiser. Concluir ou editar uma tarefa aqui também salva a mudança no Notion.',
  'onboarding.skip': 'Pular por enquanto',
  'onboarding.doneTitle': 'Tudo pronto!',
  'onboarding.doneText':
    'Agora o pato mora no canto inferior direito da tela, na barra de tarefas. Clique em Tarefas no balão dele para abrir sua lista.',
  'onboarding.go': 'Vamos lá',

  'settings.title': 'Configurações',
  'settings.general': 'Geral',
  'settings.autostart': 'Abrir ao iniciar',
  'settings.autostartHint': 'Abre o pato assim que você liga o computador.',
  'settings.language': 'Idioma',
  'settings.view': 'Lista de tarefas',
  'settings.duck': 'Pato e lembretes',
  'settings.nap': 'Cochilar quando parado',
  'settings.napHint': 'Some depois desse tempo sem ser apontado, clicado ou usado. Os lembretes e o ícone na área de notificação trazem ele de volta.',
  'settings.napNever': 'Nunca',
  'settings.minutes': '{n} min',
  'settings.reminders': 'Avisar antes do prazo',
  'settings.remindersHint': 'O pato aparece para avisar. Se ele estiver fechado, ou você estiver num app em tela cheia, chega uma notificação do Windows.',
  'settings.oneDay': '1 dia',
  'settings.hours': '{n} h',
  'view.grouped': 'Agrupada',
  'view.groupedHint': 'Dividida em Atrasadas, Hoje, Próximos 7 dias…',
  'view.filters': 'Busca e filtros',
  'view.filtersHint': 'Busca, abas e a data embaixo de cada tarefa.',
  'view.agenda': 'Agenda',
  'view.agendaHint': 'Uma linha do tempo dia a dia, que já abre no momento atual.',
  'settings.notion': 'Sincronização com o Notion',

  'notion.intro': 'As tarefas vêm destes bancos de dados a cada 5 minutos. Concluir ou editar uma tarefa aqui também salva a mudança no Notion.',
  'notion.addAnother': '+ Adicionar outro banco de dados',
  'notion.openDatabase': 'Abrir “{title}” no Notion',
  'notion.remove': 'Remover',
  'notion.reallyRemove': 'Remover junto com as tarefas?',
  'notion.open': { one: 'aberta', other: 'abertas' },
  'notion.overdue': { one: 'atrasada', other: 'atrasadas' },
  'notion.doneCount': { one: 'concluída', other: 'concluídas' },
  'notion.secretFrom': 'O mesmo segredo de “{title}”',
  'notion.newSecret': 'Um segredo novo…',
  'notion.newSecretLabel': 'Novo segredo da integração',
  'notion.dueDate': 'Prazo',
  'notion.noDate': 'sem propriedade de data',
  'notion.done': 'Conclusão',
  'notion.noDone': 'sem caixa de seleção nem status',
  'notion.lastSync': 'Última sincronização',
  'notion.syncing': 'Sincronizando…',
  'notion.never': 'nunca',
  'notion.syncNow': 'Sincronizar agora',
  'notion.step1a': 'Crie uma integração em',
  'notion.step1b': 'e copie o segredo dela.',
  'notion.step2a': 'No seu banco de dados de tarefas:',
  'notion.connections': 'Conexões',
  'notion.step2b': 'adicione a integração.',
  'notion.step3': 'Cole o segredo e o link do banco de dados abaixo.',
  'notion.secret': 'Segredo da integração',
  'notion.link': 'Link do banco de dados',
  'notion.connect': 'Conectar',
  'notion.connecting': 'Conectando…',
};

const messages: Record<Lang, Record<Key, Message>> = { en, 'pt-BR': ptBR };

let current = $state<Lang>('en');

/** The current language. */
export const lang = () => current;

export function setLang(code: string) {
  current = code === 'pt-BR' ? 'pt-BR' : 'en';
  document.documentElement.lang = current;
}

/**
 * The text for `key`, with `{name}` placeholders filled from `vars`. A text
 * with a form per count picks it by `vars.n`.
 */
export function t(key: Key, vars: Record<string, string | number> = {}): string {
  const message = messages[current][key];
  const text = typeof message === 'string' ? message : vars.n === 1 ? message.one : message.other;
  return text.replace(/\{(\w+)\}/g, (all, name) =>
    name in vars ? String(vars[name]) : all,
  );
}
