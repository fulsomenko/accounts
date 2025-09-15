// SIE Formatter Factory Tests
import { describe, it, expect, beforeEach } from 'vitest';
import { 
  DefaultSIEFormatterFactory, 
  sieFormatterFactory, 
  createSIEFormatter, 
  createFormatterExhaustive,
  type SIEFormatterFactory
} from './SIEFormatterFactory.js';
import { SIEVersion } from '../types/SIEEnums.js';
import { SIEVersionError } from '../types/SIEErrors.js';
import { SIE1Formatter } from '../formatters/SIE1Formatter.js';
import { SIE2Formatter } from '../formatters/SIE2Formatter.js';
import { SIE3Formatter } from '../formatters/SIE3Formatter.js';
import { SIE4Formatter } from '../formatters/SIE4Formatter.js';

describe('SIE Formatter Factory', () => {
  let factory: SIEFormatterFactory;

  beforeEach(() => {
    factory = new DefaultSIEFormatterFactory();
  });

  describe('DefaultSIEFormatterFactory', () => {
    it('should initialize with all supported formatters', () => {
      const supportedVersions = factory.getSupportedVersions();
      expect(supportedVersions).toEqual([
        SIEVersion.TYPE_1,
        SIEVersion.TYPE_2,
        SIEVersion.TYPE_3,
        SIEVersion.TYPE_4
      ]);
    });

    it('should create SIE1 formatter', () => {
      const formatter = factory.createFormatter(SIEVersion.TYPE_1);
      expect(formatter).toBeInstanceOf(SIE1Formatter);
    });

    it('should create SIE2 formatter', () => {
      const formatter = factory.createFormatter(SIEVersion.TYPE_2);
      expect(formatter).toBeInstanceOf(SIE2Formatter);
    });

    it('should create SIE3 formatter', () => {
      const formatter = factory.createFormatter(SIEVersion.TYPE_3);
      expect(formatter).toBeInstanceOf(SIE3Formatter);
    });

    it('should create SIE4 formatter', () => {
      const formatter = factory.createFormatter(SIEVersion.TYPE_4);
      expect(formatter).toBeInstanceOf(SIE4Formatter);
    });

    it('should return sorted versions list', () => {
      const versions = factory.getSupportedVersions();
      const sortedVersions = [...versions].sort();
      expect(versions).toEqual(sortedVersions);
    });

    it('should check version support correctly', () => {
      expect(factory.isVersionSupported(SIEVersion.TYPE_1)).toBe(true);
      expect(factory.isVersionSupported(SIEVersion.TYPE_2)).toBe(true);
      expect(factory.isVersionSupported(SIEVersion.TYPE_3)).toBe(true);
      expect(factory.isVersionSupported(SIEVersion.TYPE_4)).toBe(true);
      expect(factory.isVersionSupported(SIEVersion.TYPE_5)).toBe(false);
    });

    it('should throw error for unsupported version', () => {
      expect(() => factory.createFormatter(SIEVersion.TYPE_5))
        .toThrow(SIEVersionError);
    });

    it('should throw error with correct details for unsupported version', () => {
      try {
        factory.createFormatter(SIEVersion.TYPE_5);
        expect.fail('Should have thrown SIEVersionError');
      } catch (error) {
        expect(error).toBeInstanceOf(SIEVersionError);
        const sieError = error as SIEVersionError;
        expect(sieError.requestedVersion).toBe(SIEVersion.TYPE_5);
        expect(sieError.supportedVersions).toContain(SIEVersion.TYPE_1);
        expect(sieError.supportedVersions).toContain(SIEVersion.TYPE_4);
      }
    });

    it('should create new instances each time', () => {
      const formatter1 = factory.createFormatter(SIEVersion.TYPE_4);
      const formatter2 = factory.createFormatter(SIEVersion.TYPE_4);
      expect(formatter1).not.toBe(formatter2);
      expect(formatter1).toBeInstanceOf(SIE4Formatter);
      expect(formatter2).toBeInstanceOf(SIE4Formatter);
    });
  });

  describe('Factory Extension Methods', () => {
    it('should allow registering custom formatter', () => {
      const customFactory = new DefaultSIEFormatterFactory();
      const mockFormatter = { format: () => 'custom format' };
      const customFormatterFactory = () => mockFormatter as any;

      customFactory.registerFormatter(SIEVersion.TYPE_5, customFormatterFactory);
      
      expect(customFactory.isVersionSupported(SIEVersion.TYPE_5)).toBe(true);
      const formatter = customFactory.createFormatter(SIEVersion.TYPE_5);
      expect(formatter).toBe(mockFormatter);
    });

    it('should allow unregistering formatter', () => {
      const customFactory = new DefaultSIEFormatterFactory();
      
      expect(customFactory.isVersionSupported(SIEVersion.TYPE_1)).toBe(true);
      const result = customFactory.unregisterFormatter(SIEVersion.TYPE_1);
      expect(result).toBe(true);
      expect(customFactory.isVersionSupported(SIEVersion.TYPE_1)).toBe(false);
    });

    it('should return false when unregistering non-existent formatter', () => {
      const customFactory = new DefaultSIEFormatterFactory();
      const result = customFactory.unregisterFormatter(SIEVersion.TYPE_5);
      expect(result).toBe(false);
    });

    it('should update supported versions after registration', () => {
      const customFactory = new DefaultSIEFormatterFactory();
      const initialVersions = customFactory.getSupportedVersions();
      
      const mockFormatter = { format: () => 'custom' } as any;
      customFactory.registerFormatter(SIEVersion.TYPE_5, () => mockFormatter);
      
      const updatedVersions = customFactory.getSupportedVersions();
      expect(updatedVersions).toHaveLength(initialVersions.length + 1);
      expect(updatedVersions).toContain(SIEVersion.TYPE_5);
    });
  });

  describe('Singleton Factory', () => {
    it('should provide singleton instance', () => {
      expect(sieFormatterFactory).toBeInstanceOf(DefaultSIEFormatterFactory);
    });

    it('should be the same instance across imports', () => {
      const factory1 = sieFormatterFactory;
      const factory2 = sieFormatterFactory;
      expect(factory1).toBe(factory2);
    });

    it('should support all standard versions', () => {
      const supportedVersions = sieFormatterFactory.getSupportedVersions();
      expect(supportedVersions).toContain(SIEVersion.TYPE_1);
      expect(supportedVersions).toContain(SIEVersion.TYPE_2);
      expect(supportedVersions).toContain(SIEVersion.TYPE_3);
      expect(supportedVersions).toContain(SIEVersion.TYPE_4);
    });
  });

  describe('Convenience Functions', () => {
    it('should create formatter using convenience function', () => {
      const formatter = createSIEFormatter(SIEVersion.TYPE_4);
      expect(formatter).toBeInstanceOf(SIE4Formatter);
    });

    it('should use singleton factory in convenience function', () => {
      const formatter1 = createSIEFormatter(SIEVersion.TYPE_1);
      const formatter2 = sieFormatterFactory.createFormatter(SIEVersion.TYPE_1);
      
      expect(formatter1).toBeInstanceOf(SIE1Formatter);
      expect(formatter2).toBeInstanceOf(SIE1Formatter);
      // Different instances but same type
      expect(formatter1).not.toBe(formatter2);
    });

    it('should throw error for unsupported version in convenience function', () => {
      expect(() => createSIEFormatter(SIEVersion.TYPE_5))
        .toThrow(SIEVersionError);
    });
  });

  describe('Exhaustive Formatter Creation', () => {
    it('should create SIE1 formatter exhaustively', () => {
      const formatter = createFormatterExhaustive(SIEVersion.TYPE_1);
      expect(formatter).toBeInstanceOf(SIE1Formatter);
    });

    it('should create SIE2 formatter exhaustively', () => {
      const formatter = createFormatterExhaustive(SIEVersion.TYPE_2);
      expect(formatter).toBeInstanceOf(SIE2Formatter);
    });

    it('should create SIE3 formatter exhaustively', () => {
      const formatter = createFormatterExhaustive(SIEVersion.TYPE_3);
      expect(formatter).toBeInstanceOf(SIE3Formatter);
    });

    it('should create SIE4 formatter exhaustively', () => {
      const formatter = createFormatterExhaustive(SIEVersion.TYPE_4);
      expect(formatter).toBeInstanceOf(SIE4Formatter);
    });

    it('should throw error for TYPE_5 in exhaustive creation', () => {
      expect(() => createFormatterExhaustive(SIEVersion.TYPE_5))
        .toThrow(SIEVersionError);
      
      try {
        createFormatterExhaustive(SIEVersion.TYPE_5);
        expect.fail('Should have thrown error');
      } catch (error) {
        expect(error).toBeInstanceOf(SIEVersionError);
        const sieError = error as SIEVersionError;
        expect(sieError.message).toContain('SIE Type 5 XML formatter not yet implemented');
        expect(sieError.requestedVersion).toBe(SIEVersion.TYPE_5);
      }
    });
  });

  describe('Error Handling', () => {
    it('should provide detailed error information', () => {
      try {
        factory.createFormatter(99 as SIEVersion);
        expect.fail('Should have thrown error');
      } catch (error) {
        expect(error).toBeInstanceOf(SIEVersionError);
        const sieError = error as SIEVersionError;
        expect(sieError.requestedVersion).toBe(99);
        expect(sieError.supportedVersions).toEqual([
          SIEVersion.TYPE_1,
          SIEVersion.TYPE_2,
          SIEVersion.TYPE_3,
          SIEVersion.TYPE_4
        ]);
        expect(sieError.context?.availableVersions).toBeDefined();
      }
    });

    it('should handle invalid version gracefully', () => {
      expect(() => factory.createFormatter(-1 as SIEVersion))
        .toThrow('SIE version -1 is not supported');
    });
  });

  describe('Edge Cases', () => {
    it('should handle repeated registration of same version', () => {
      const customFactory = new DefaultSIEFormatterFactory();
      const mockFormatter1 = { format: () => 'version1' } as any;
      const mockFormatter2 = { format: () => 'version2' } as any;
      
      customFactory.registerFormatter(SIEVersion.TYPE_5, () => mockFormatter1);
      customFactory.registerFormatter(SIEVersion.TYPE_5, () => mockFormatter2);
      
      const formatter = customFactory.createFormatter(SIEVersion.TYPE_5);
      expect(formatter).toBe(mockFormatter2); // Should use the latest registration
    });

    it('should maintain version order after registration/unregistration', () => {
      const customFactory = new DefaultSIEFormatterFactory();
      
      // Add TYPE_5
      customFactory.registerFormatter(SIEVersion.TYPE_5, () => ({ format: () => '' } as any));
      let versions = customFactory.getSupportedVersions();
      expect(versions).toEqual([1, 2, 3, 4, 5]); // Should be sorted
      
      // Remove TYPE_3
      customFactory.unregisterFormatter(SIEVersion.TYPE_3);
      versions = customFactory.getSupportedVersions();
      expect(versions).toEqual([1, 2, 4, 5]); // Should remain sorted
    });

    it('should handle concurrent access safely', () => {
      const customFactory = new DefaultSIEFormatterFactory();
      
      // Simulate concurrent access
      const promises = Array.from({ length: 10 }, (_, i) => 
        Promise.resolve().then(() => customFactory.createFormatter(SIEVersion.TYPE_4))
      );
      
      return Promise.all(promises).then(formatters => {
        expect(formatters).toHaveLength(10);
        formatters.forEach(formatter => {
          expect(formatter).toBeInstanceOf(SIE4Formatter);
        });
        
        // All should be different instances
        const uniqueFormatters = new Set(formatters);
        expect(uniqueFormatters.size).toBe(10);
      });
    });
  });
});