Feature: Unlink an issue
  People allowed to write in a project unlink issues from its draft features.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"

  Scenario: Unlinking an issue
    Given I am signed in as Alice
    When I want to link an issue with:
      | feature       | Sign up    |
      | issue tracker | jira       |
      | link          | https://rocket.atlassian.net/browse/RKT-12 |
    And I want to unlink the issue with:
      | feature | Sign up    |
      | issue   | https://rocket.atlassian.net/browse/RKT-12 |
    Then the answer contains:
      | issues | nothing |

  Scenario: The issue is not linked to the feature
    Given I am signed in as Alice
    When I want to link an issue with:
      | feature       | Sign up    |
      | issue tracker | jira       |
      | link          | https://rocket.atlassian.net/browse/RKT-12 |
    And I want to unlink the issue with:
      | feature | Sign up    |
      | issue   | https://rocket.atlassian.net/browse/RKT-12 |
    And I want to unlink the issue with:
      | feature | Sign up    |
      | issue   | https://rocket.atlassian.net/browse/RKT-12 |
    Then it fails because the issue does not exist

  Scenario: Only draft features can be unlinked from issues
    Given I am signed in as Alice
    When I want to link an issue with:
      | feature       | Sign up    |
      | issue tracker | jira       |
      | link          | https://rocket.atlassian.net/browse/RKT-12 |
    And I want to mark the feature ready to dev with:
      | feature | Sign up |
    And I want to unlink the issue with:
      | feature | Sign up    |
      | issue   | https://rocket.atlassian.net/browse/RKT-12 |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot unlink issues
    Given I am signed in as Alice
    When I want to link an issue with:
      | feature       | Sign up    |
      | issue tracker | jira       |
      | link          | https://rocket.atlassian.net/browse/RKT-12 |
    And Bob wants to unlink the issue with:
      | feature | Sign up    |
      | issue   | https://rocket.atlassian.net/browse/RKT-12 |
    Then it fails because I am not allowed to write in the project
