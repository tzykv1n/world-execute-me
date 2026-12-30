# Maintainer: tzykv1n
pkgname=world-execute-me
pkgver=0.1.0
pkgrel=1
pkgdesc="world.execute(me); — Real-time ASCII/Braille fluid physics, math art, and hyper-referenced terminal experience for Mili's GodDrinksJava"
arch=('x86_64' 'aarch64')
url="https://github.com/tzykv1n/world-execute-me"
license=('MIT')
depends=('alsa-lib')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::$url/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('SKIP')

build() {
  cd "$pkgname-$pkgver"
  cargo build --release --locked
}

package() {
  cd "$pkgname-$pkgver"
  install -Dm755 "target/release/$pkgname" "$pkgdir/usr/bin/$pkgname"
  ln -s "$pkgname" "$pkgdir/usr/bin/world.execute"
  ln -s "$pkgname" "$pkgdir/usr/bin/GodDrinksJava"
  install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
  install -Dm644 README.md "$pkgdir/usr/share/doc/$pkgname/README.md"
}
