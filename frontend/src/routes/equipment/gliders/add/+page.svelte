<script lang="ts">
  import {onMount} from 'svelte';

  import {requireLogin} from '#lib/auth.ts';
  import Flashes from '#lib/components/Flashes.svelte';
  import {i18n} from '#lib/i18n.ts';
  import {loginState} from '#lib/stores.ts';

  import {resolve} from '$app/paths';

  import GliderForm from '../GliderForm.svelte';

  onMount(() => {
    requireLogin($loginState, '/equipment/gliders/add/');
  });
</script>

<nav class="breadcrumb" aria-label="breadcrumbs">
  <ul>
    <li><a href={resolve('/')}>{$i18n.t('navigation.home')}</a></li>
    <li><a href={resolve('equipment/')}>{$i18n.t('navigation.equipment')}</a></li>
    <li class="is-active">
      <a href={resolve('equipment/gliders/add/')} aria-current="page">
        {$i18n.t('glider.title--add-glider')}
      </a>
    </li>
  </ul>
</nav>

<Flashes />

<GliderForm>
  <h2 slot="title" class="title is-2">{$i18n.t('glider.title--add-glider')}</h2>
</GliderForm>
