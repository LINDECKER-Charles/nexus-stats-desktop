import { inject } from '@angular/core';
import type { Routes } from '@angular/router';

import { requireAccount, requireNoAccount, requireSession } from './core/routing/account.guards';
import { confirmLeaving } from './core/routing/leave.guard';
import { POSTS_SHOWN } from './core/state/posts-shown';

export const routes: Routes = [
  {
    path: 'welcome',
    canActivate: [requireNoAccount],
    loadComponent: () =>
      import('./features/onboarding/onboarding.page').then((m) => m.OnboardingPage),
  },
  {
    path: 'add-profile',
    canActivate: [requireSession, requireAccount],
    loadComponent: () =>
      import('./features/onboarding/onboarding.page').then((m) => m.OnboardingPage),
  },
  {
    path: '',
    canActivate: [requireAccount],
    loadComponent: () => import('./layout/shell.page').then((m) => m.ShellPage),
    children: [
      { path: '', pathMatch: 'full', redirectTo: 'dashboard' },
      {
        path: 'dashboard',
        loadComponent: () =>
          import('./features/dashboard/dashboard.page').then((m) => m.DashboardPage),
      },
      {
        path: 'mods',
        loadComponent: () => import('./features/mods/mods.page').then((m) => m.ModsPage),
      },
      {
        // Before `mods/:uid`, which would take it for a mod.
        path: 'mods/posts',
        canMatch: [() => inject(POSTS_SHOWN)],
        canDeactivate: [confirmLeaving],
        loadComponent: () => import('./features/mods/posts/posts.page').then((m) => m.PostsPage),
      },
      {
        path: 'mods/:uid',
        loadComponent: () => import('./features/mods/mod-detail.page').then((m) => m.ModDetailPage),
      },
      {
        path: 'videos',
        loadComponent: () => import('./features/videos/videos.page').then((m) => m.VideosPage),
      },
      {
        path: 'videos/add',
        canDeactivate: [confirmLeaving],
        loadComponent: () =>
          import('./features/videos/add/add-videos.page').then((m) => m.AddVideosPage),
      },
      {
        path: 'videos/:id',
        loadComponent: () => import('./features/videos/detail/video.page').then((m) => m.VideoPage),
      },
      {
        path: 'analytics',
        loadComponent: () =>
          import('./features/analytics/analytics.page').then((m) => m.AnalyticsPage),
      },
      {
        path: 'activity',
        loadComponent: () =>
          import('./features/activity/activity.page').then((m) => m.ActivityPage),
      },
      {
        path: 'alerts',
        loadComponent: () => import('./features/alerts/alerts.page').then((m) => m.AlertsPage),
      },
      {
        path: 'settings',
        loadComponent: () =>
          import('./features/settings/settings.page').then((m) => m.SettingsPage),
      },
    ],
  },
  { path: '**', redirectTo: '' },
];
