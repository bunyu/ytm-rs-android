package io.github.gabialonso.ytmrs;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.os.IBinder;
import android.os.PowerManager;
import android.util.Log;

/** Keeps Rust downloads alive with the screen off, independently of playback. */
public class DownloadService extends Service {
    private static final String CHANNEL = "downloads";
    private static final int ID = 2;
    private static DownloadService running;
    private static String title = "Preparing downloads…";
    private static int finished, total;
    private static boolean active;
    private PowerManager.WakeLock wakeLock;

    // Called on the main thread by Bridge.
    static void progress(Context context, String song, int done, int count) {
        title = song;
        finished = done;
        total = count;
        active = true;
        if (running != null) {
            running.getSystemService(NotificationManager.class).notify(ID, running.notification());
        } else {
            try {
                context.startForegroundService(new Intent(context, DownloadService.class));
            } catch (Exception e) {
                Log.w("ytm-rs", "Could not start download service", e);
            }
        }
    }

    static void finish(Context context) {
        active = false;
        context.stopService(new Intent(context, DownloadService.class));
    }

    @Override
    public void onCreate() {
        super.onCreate();
        running = this;
        NotificationChannel channel = new NotificationChannel(CHANNEL, "Downloads", NotificationManager.IMPORTANCE_LOW);
        channel.setShowBadge(false);
        getSystemService(NotificationManager.class).createNotificationChannel(channel);
        wakeLock = getSystemService(PowerManager.class).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "ytm-rs:downloads");
        // Android 15+ limits background data-sync foreground services to six hours.
        wakeLock.acquire(6 * 60 * 60 * 1000L);
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        startForeground(ID, notification(), ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC);
        if (!active) stopSelf();
        // The native runtime cannot reconstruct an interrupted job after process death.
        return START_NOT_STICKY;
    }

    private Notification notification() {
        PendingIntent open = PendingIntent.getActivity(this, 0,
                new Intent(this, MainActivity.class),
                PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
        return new Notification.Builder(this, CHANNEL)
                .setSmallIcon(R.drawable.ic_notification)
                .setContentTitle("Downloading music")
                .setContentText(title + (total > 0 ? " • " + finished + "/" + total : ""))
                .setContentIntent(open)
                .setProgress(total, finished, total == 0)
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .setShowWhen(false)
                .build();
    }

    @Override
    public void onTimeout(int startId, int fgsType) {
        Bridge.onDownloadTimeout();
        active = false;
        stopForeground(STOP_FOREGROUND_REMOVE);
        stopSelf();
    }

    @Override
    public void onDestroy() {
        running = null;
        if (wakeLock != null && wakeLock.isHeld()) wakeLock.release();
        stopForeground(STOP_FOREGROUND_REMOVE);
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
