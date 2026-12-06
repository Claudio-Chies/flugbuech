<script lang="ts">
  import {apiDelete, apiPost, extractResponseError} from '#lib/api.ts';
  import {u8aToBase64} from '#lib/base64.ts';
  import DialogModal from '#lib/components/DialogModal.svelte';
  import MessageModal from '#lib/components/MessageModal.svelte';
  import {localIsoDate, MAX_REPORT_SIZE_BYTES, type MaintenanceEntry} from '#lib/equipment.ts';
  import {i18n} from '#lib/i18n.ts';

  import {resolve} from '$app/paths';

  interface Props {
    /**
     * Maintenance entries, newest first.
     */
    entries: MaintenanceEntry[];
    /**
     * API URL of the entry collection, e.g. `/api/v1/gliders/1/checks`.
     */
    apiBaseUrl: string;
    /**
     * Whether a description is required.
     */
    descriptionRequired: boolean;
    /**
     * Translated labels.
     */
    labels: {
      addEntry: string;
      editEntry: string;
      deleteEntry: string;
      description: string;
      descriptionHint: string;
      noEntries: string;
    };
    /**
     * Called after an entry was added, updated or deleted.
     */
    onChange: () => void;
  }

  const {entries, apiBaseUrl, descriptionRequired, labels, onChange}: Props = $props();

  // Form state
  let formVisible = $state(false);
  let editingEntry: MaintenanceEntry | undefined = $state();
  let date = $state('');
  let description = $state('');
  let files: FileList | undefined = $state();
  let removeReport = $state(false);

  // Selecting a new file replaces the report, so "remove report" no longer applies
  $effect(() => {
    if (files?.[0] !== undefined) {
      removeReport = false;
    }
  });
  let fieldError: string | undefined = $state();
  let submitting = $state(false);

  // Delete state
  let entryToDelete: MaintenanceEntry | undefined = $state();
  let deleting = $state(false);

  // Errors
  let apiError: {type: 'authentication'} | {type: 'api-error'; message: string} | undefined =
    $state();

  function openForm(entry?: MaintenanceEntry): void {
    editingEntry = entry;
    date = entry?.date ?? localIsoDate();
    description = entry?.description ?? '';
    files = undefined;
    removeReport = false;
    fieldError = undefined;
    formVisible = true;
  }

  function closeForm(): void {
    formVisible = false;
    editingEntry = undefined;
  }

  async function readFileAsBase64(file: File): Promise<string> {
    const buffer = await file.arrayBuffer();
    return u8aToBase64(new Uint8Array(buffer), {urlSafe: true, noPad: true});
  }

  async function handleResponse(response: Response, successCodes: number[]): Promise<boolean> {
    if (successCodes.includes(response.status)) {
      return true;
    }
    if (response.status === 401) {
      apiError = {type: 'authentication'};
    } else {
      apiError = {type: 'api-error', message: await extractResponseError(response)};
    }
    return false;
  }

  async function submitForm(): Promise<void> {
    fieldError = undefined;
    if (date === '') {
      fieldError = $i18n.t('maintenance.warning--date-empty');
      return;
    }
    if (descriptionRequired && description.trim() === '') {
      fieldError = $i18n.t('maintenance.warning--description-empty');
      return;
    }
    const file = files?.[0];
    if (file !== undefined && file.size > MAX_REPORT_SIZE_BYTES) {
      fieldError = $i18n.t('maintenance.warning--report-too-large', {
        maxMib: MAX_REPORT_SIZE_BYTES / 1024 / 1024,
      });
      return;
    }

    submitting = true;
    try {
      const body: Record<string, unknown> = {date, description, removeReport};
      if (file !== undefined) {
        try {
          body.reportData = await readFileAsBase64(file);
        } catch (error) {
          console.error('Could not read report file:', error);
          fieldError = $i18n.t('maintenance.error--report-unreadable');
          return;
        }
      }
      const url = editingEntry === undefined ? apiBaseUrl : `${apiBaseUrl}/${editingEntry.id}`;
      const response = await apiPost(url, body);
      if (await handleResponse(response, [201, 204])) {
        closeForm();
        onChange();
      }
    } finally {
      submitting = false;
    }
  }

  async function deleteEntry(): Promise<void> {
    if (entryToDelete === undefined) {
      return;
    }
    deleting = true;
    const response = await apiDelete(`${apiBaseUrl}/${entryToDelete.id}`);
    entryToDelete = undefined;
    deleting = false;
    if (await handleResponse(response, [204])) {
      onChange();
    }
  }
</script>

{#if apiError?.type === 'authentication'}
  <MessageModal
    type="warning"
    title={$i18n.t('common.error--authentication-error')}
    message={$i18n.t('common.error--login-session-expired')}
    showClose={false}
  >
    <section slot="buttons">
      <a href={resolve('auth/login/')} class="button is-warning">{$i18n.t('navigation.login')}</a>
    </section>
  </MessageModal>
{:else if apiError?.type === 'api-error'}
  <MessageModal
    type="error"
    title={$i18n.t('common.error--api-error')}
    message={$i18n.t('maintenance.error--api-error', {message: apiError.message})}
    showClose={true}
    on:closed={() => (apiError = undefined)}
  />
{:else if entryToDelete !== undefined}
  <DialogModal
    title={labels.deleteEntry}
    message={$i18n.t('maintenance.prose--delete-confirm', {date: entryToDelete.date})}
    dialogClass="is-danger"
  >
    <section slot="buttons">
      <button class="button is-white" onclick={() => (entryToDelete = undefined)}>
        {$i18n.t('common.action--no-cancel')}
      </button>
      <button class="button is-danger" disabled={deleting} onclick={() => void deleteEntry()}>
        {$i18n.t('common.action--yes-delete')}
      </button>
    </section>
  </DialogModal>
{/if}

{#if !formVisible}
  <p class="content">
    <button class="button is-primary" onclick={() => openForm()}>{labels.addEntry}</button>
  </p>
{:else}
  <div class="box">
    <h4 class="title is-5">
      {editingEntry === undefined ? labels.addEntry : labels.editEntry}
    </h4>
    <form
      method="post"
      onsubmit={(event) => {
        event.preventDefault();
        void submitForm();
      }}
    >
      <label class="label" for="maintenance-date">{$i18n.t('maintenance.title--date')} *</label>
      <div class="field">
        <div class="control">
          <input
            class="input"
            type="date"
            id="maintenance-date"
            name="date"
            bind:value={date}
            required
          />
        </div>
      </div>

      <label class="label" for="maintenance-description">
        {labels.description}{#if descriptionRequired}&nbsp;*{/if}
      </label>
      <div class="field">
        <div class="control">
          <textarea
            class="textarea"
            id="maintenance-description"
            name="description"
            rows="3"
            bind:value={description}></textarea>
          <p class="formhint">{labels.descriptionHint}</p>
        </div>
      </div>

      <label class="label" for="maintenance-report">{$i18n.t('maintenance.title--report')}</label>
      {#if editingEntry?.hasReport}
        <div class="field">
          <label class="checkbox">
            <input
              type="checkbox"
              bind:checked={removeReport}
              disabled={files?.[0] !== undefined}
            />
            {$i18n.t('maintenance.prose--remove-report')}
          </label>
        </div>
      {/if}
      <div class="field">
        <div class="file has-name">
          <label class="file-label">
            <input
              id="maintenance-report"
              type="file"
              class="file-input"
              accept="application/pdf,.pdf"
              bind:files
            />
            <span class="file-cta">
              <span class="file-icon">
                <i class="fa-solid fa-upload"></i>
              </span>
              <span class="file-label">
                {editingEntry?.hasReport
                  ? $i18n.t('maintenance.prose--click-to-replace-report')
                  : $i18n.t('maintenance.prose--click-to-upload-report')}
              </span>
            </span>
            <span class="file-name">
              {files?.[0]?.name ?? $i18n.t('maintenance.prose--no-file-selected')}
            </span>
          </label>
        </div>
        <p class="formhint">
          {$i18n.t('maintenance.hint--report', {maxMib: MAX_REPORT_SIZE_BYTES / 1024 / 1024})}
        </p>
      </div>

      {#if fieldError !== undefined}
        <div class="field-error">{$i18n.t('common.error', {message: fieldError})}</div>
      {/if}

      <div class="field is-grouped">
        <div class="control">
          <button class="button is-primary" type="submit" disabled={submitting}>
            {$i18n.t('maintenance.action--save')}
          </button>
        </div>
        <div class="control">
          <button class="button is-white" type="button" onclick={closeForm}>
            {$i18n.t('maintenance.action--cancel')}
          </button>
        </div>
      </div>
    </form>
  </div>
{/if}

{#if entries.length === 0}
  <p class="content"><em>{labels.noEntries}</em></p>
{:else}
  <div class="table-container">
    <table class="table is-fullwidth is-striped is-hoverable">
      <thead>
        <tr>
          <th>{$i18n.t('maintenance.column--date')}</th>
          <th>{labels.description}</th>
          <th>{$i18n.t('maintenance.column--report')}</th>
          <th>{$i18n.t('maintenance.column--actions')}</th>
        </tr>
      </thead>
      <tbody>
        {#each entries as entry (entry.id)}
          <tr>
            <td class="nowrap">{entry.date}</td>
            <td class="description">{entry.description ?? '-'}</td>
            <td>
              {#if entry.hasReport}
                <a
                  class="icon"
                  href="{apiBaseUrl}/{entry.id}/report"
                  rel="external"
                  title={$i18n.t('maintenance.action--download-report')}
                  aria-label={$i18n.t('maintenance.action--download-report')}
                  download
                >
                  <i class="fa-solid fa-file-pdf"></i>
                </a>
              {:else}
                -
              {/if}
            </td>
            <td class="nowrap">
              <button
                class="icon"
                title={labels.editEntry}
                aria-label={labels.editEntry}
                onclick={() => openForm(entry)}
              >
                <i class="fas fa-pen-square"></i>
              </button>
              <button
                class="icon has-text-danger"
                title={labels.deleteEntry}
                aria-label={labels.deleteEntry}
                onclick={() => (entryToDelete = entry)}
              >
                <i class="fa-solid fa-trash-alt"></i>
              </button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{/if}

<style>
  table button {
    background-color: transparent;
    border: none;
    cursor: pointer;
    color: inherit;
  }

  table button.has-text-danger:hover i {
    color: #c41e1e;
  }

  .nowrap {
    white-space: nowrap;
  }

  .description {
    white-space: pre-line;
  }
</style>
